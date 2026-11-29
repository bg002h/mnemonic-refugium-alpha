#!/usr/bin/env python3
"""J3-PLAN-OPEN answers' fold: the code and test edits, ported into the parts.

Each entry replaces one text, which must occur exactly once in its part
file. The new texts are the dev worktree's (mr-j3-fold-dev, b97cf64d plus
the answers' changes, measured: 4200 tests run: 4200 passed).
"""
import pathlib
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
DEV = pathlib.Path("/scratch/code/shibboleth/mr-j3-fold-dev")


def rep(name, old, new, cnt=1):
    p = P / name
    s = p.read_text()
    n = s.count(old)
    if n != cnt:
        sys.exit(f"{name}: {n} occurrences of {old[:100]!r}")
    p.write_text(s.replace(old, new))


def dev(path):
    return (DEV / path).read_text()


def fn_text(path, name):
    """The doc comment, attribute and body of `fn name()` in a dev file."""
    s = dev(path)
    i = s.index(f"\nfn {name}()")
    # back up over `#[test]` and the doc comment
    lines = s[:i].split("\n")
    k = len(lines)
    while k > 0 and (lines[k - 1].startswith("///") or lines[k - 1].startswith("#[")):
        k -= 1
    start = len("\n".join(lines[:k])) + 1
    j = s.find("\n}\n", i) + 3
    return s[start:j]


# ---- Q2 (V) ----
rep("V-green.md", """/// §5f step 7: a seat ITEM or a `--held` seat naming no card seat; `seats`
/// the card's seats ascending, joined as a list.""", """/// §5f step 7: a seat ITEM, an `mk1@<i>` item (J3-PLAN-OPEN Q2, B) or a
/// `--held` seat naming no card seat; `seats` the card's seats ascending,
/// joined as a list.""")
rep("V-green.md", """                    _ => return Some(lost_text::at86_no_seat(&text, letter(*l))),
                }
            }
            _ => {}
""", """                    _ => return Some(lost_text::at86_no_seat(&text, letter(*l))),
                }
            }
            // An `mk1@<i>` item naming no card seat (J3-PLAN-OPEN Q2, B).
            Item::Mk1(i) if usize::from(*i) >= n => {
                return Some(lost_text::no_such_seat(&text, &d, *i, &seat_list(c0)));
            }
            _ => {}
""")
# ---- Q7 (V) ----
rep("V-green.md", """    #[arg(long, value_name = "L,…", value_parser = mr_codec::chain_text::parse_root_letters)]
    pub root_letters: Option<BTreeSet<u8>>,
""", """    #[arg(long, value_name = "L,…", value_parser = mr_codec::chain_text::parse_root_letters)]
    pub root_letters: Option<BTreeSet<u8>>,
    /// A card of another set of yours on these origin paths (one card per
    /// value, as `--card`; repeat for each): the successor command's new
    /// letters are then fresh of it too, as `create --sibling` requires.
    /// It is not a card of this chain and is not analysed.
    #[arg(long, value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false })]
    pub sibling: Vec<String>,
""")
rep("V-green.md", """    /// `--root-letters` (letters 1 … 15).
    pub(crate) root_letters: Option<BTreeSet<u8>>,
""", """    /// `--root-letters` (letters 1 … 15).
    pub(crate) root_letters: Option<BTreeSet<u8>>,
    /// Each `--sibling` card, in the order given (read for its letters
    /// only: AT47's letters step; J3-PLAN-OPEN Q7, C+).
    pub(crate) siblings: Vec<Card>,
""")
rep("V-green.md", """    let cards = crate::common::read_chain_cards(&v.strings, &a.chain.card, network)?;
""", """    let cards = crate::common::read_chain_cards(&v.strings, &a.chain.card, network)?;
    // Step 3, each `--sibling` value (spec §5f *`--sibling`*): read as a
    // `--card` value is, "sibling <k>: " in place of "card <n>: ".
    let siblings: Vec<Card> = a
        .sibling
        .iter()
        .enumerate()
        .map(|(k, x)| {
            crate::common::read_card(&crate::common::card_value_strings(x), network).map_err(
                |mut f| {
                    f.message = format!("sibling {}: {}", k + 1, f.message);
                    f
                },
            )
        })
        .collect::<Result<_, _>>()?;
""")
rep("V-green.md", """        root_letters: a.root_letters.clone(),
        tip,
""", """        root_letters: a.root_letters.clone(),
        siblings,
        tip,
""")
# ---- Q7 (S) ----
rep("S-green.md", """pub const AT47_NO_PATH_CONVENTION: &str =
    "this card has no path convention: its successor is a full move, every seat at a new round";
""", """pub const AT47_NO_PATH_CONVENTION: &str =
    "this card has no path convention: its successor is a full move, every seat at a new round";

/// §5f *AT47*, line 2a: line 3 or 4 prints and the run was given no
/// `--sibling` (J3-PLAN-OPEN Q7, C+).
pub const AT47_SIBLING_HINT: &str = "these letters leave out only what the cards given to this run name: if you have another card on these origin paths (one the command below takes as `--sibling`), run this again with each such card as `--sibling` before you make any seed";
""")
rep("S-green.md", """    let used: BTreeSet<u8> = cards.iter().flat_map(letters_named).collect();
""", """    let used: BTreeSet<u8> = cards
        .iter()
        .chain(run.siblings.iter())
        .flat_map(letters_named)
        .collect();
""")
rep("S-green.md", """    // Line 2.
    if room {
        out.push(lost_text::AT47_NO_PATH_CONVENTION);
    }
""", """    // Line 2.
    if room {
        out.push(lost_text::AT47_NO_PATH_CONVENTION);
    }
    // Line 2a (J3-PLAN-OPEN Q7, C+): line 3 or 4 prints and no `--sibling`
    // was given.
    if (!seats.is_empty() || new_parent) && run.siblings.is_empty() {
        out.push(lost_text::AT47_SIBLING_HINT);
    }
""")
# ---- Q3 (M) ----
rep("M-green.md", """    // Plan D9 (c): the member line ends with the shape's display id. Every
    // line in card seats (J3 Build impact (14)), but the `script:` line,
    // which keeps the shape's own numbering (Build impact (13)).
    let mut member: Vec<String> = describe::member_lines(ev, e, s)?
        .into_iter()
        .map(|l| {
            if l.starts_with("script: ") {
                l
            } else {
                shape.in_card_seats(&l)
            }
        })
        .collect();""", """    // Plan D9 (c): the member line ends with the shape's display id. Every
    // line in card seats (J3 Build impact (14); J3-PLAN-OPEN Q3, B).
    let mut member: Vec<String> = describe::member_lines(ev, e, s)?
        .into_iter()
        .map(|l| shape.in_card_seats(&l))
        .collect();""")
rep("M-red.md", '    has_line(&t, "shape 1: script: wsh(and_v(v:pkh(@2),after(1051560)))");',
    '    has_line(&t, "shape 1: script: wsh(and_v(v:pkh(@1),after(1051560)))");')
rep("M-red.md", """/// TRACE `fj3_member_renumbered_member_lines` (Build impact (14), `member`'s
/// member lines, deadline lines, far-lock lines and unlocked-here line;
/// Build impact (13)'s `script:` line unchanged; plan step M). Mutations it
/// kills: `member` printing `describe::member_lines`' `drops:` (leg 1),
/// mapping its `script:` line too (leg 1: "pkh(@1)"), and printing""", """/// TRACE `fj3_member_renumbered_member_lines` (Build impact (14), `member`'s
/// member lines, deadline lines, far-lock lines and unlocked-here line, the
/// `script:` line in card seats too (J3-PLAN-OPEN Q3, B); plan step M).
/// Mutations it kills: `member` printing `describe::member_lines`' `drops:`
/// (leg 1), leaving its `script:` line unmapped (leg 1: "pkh(@2)"), and printing""")
# ---- Q9 (K) ----
OH = "destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device can spend, in this order:"
OA = "  (a) a member of another card already in every kit on which no child that was ever on the lost device, or on any device or cloud backup synced with it, fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)"
OB = "  (b) a member of this card's successor (`mr lost-or-stolen` with `hot` prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)"
NH = "destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device or of a compromised seed can spend, in this order:"
NA = "  (a) a member of another card already in every kit on which no compromised seed (a stolen one, or a child that was ever on the lost device, or on any device or cloud backup synced with it) fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)"
NB = "  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)"
rep("K-red.md", OH, NH)
rep("K-red.md", OA, NA)
rep("K-red.md", OB, NB, 2)  # R701 and R710
# K3: one replace edit from the header to (c) (an edit ID is a letter and a
# number, so no "K3a"; the four lines are contiguous).
rep("K-green.md", """#### Edit K3: `crates/mr-codec/src/handout.rs` (replace)

````rust
        "  (b) a member of the new set, once it is in every kit, where such a path is open".into(),""", """#### Edit K3: `crates/mr-codec/src/handout.rs` (replace)

````rust
        "destination (§7a): never a member of a compromised card; always a place where a path of \\
         your own cold keys is open from the moment the funds arrive and no key of the lost \\
         device can spend, in this order:"
            .into(),
        "  (a) a member of another card already in every kit on which no child that was ever on \\
         the lost device, or on any device or cloud backup synced with it, fills any seat, and \\
         such a path is open (take it with `mr address` on that card, every receive guardrail on)"
            .into(),
        "  (b) a member of the new set, once it is in every kit, where such a path is open".into(),""")
rep("K-green.md", """````rust
        // Spec §5f *The hot-device recipe per shape* (fold J, slice J3,
        // Build impact (10)): the (b) and (c) lines; the others unchanged.
        "  (b) a member of this card's successor (`mr lost-or-stolen` with `hot` prints its \\
         command), once it is in every kit, in a shape that replaces a swept one or a shape it \\
         carries over, where such a path is open (take it with `mr address` on the successor)"
            .into(),""", """````rust
        // Spec §5f *The hot-device recipe per shape* (fold J, slice J3,
        // Build impact (10), with its erratum J3-PLAN-OPEN Q9, B+): the
        // header, (a), (b) and (c) lines; the others unchanged.
        "destination (§7a): never a member of a compromised card; always a place where a path of \\
         your own cold keys is open from the moment the funds arrive and no key of the lost \\
         device or of a compromised seed can spend, in this order:"
            .into(),
        "  (a) a member of another card already in every kit on which no compromised seed (a \\
         stolen one, or a child that was ever on the lost device, or on any device or cloud \\
         backup synced with it) fills any seat, and such a path is open (take it with `mr \\
         address` on that card, every receive guardrail on)"
            .into(),
        "  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is \\
         lost or stolen, prints its command), once it is in every kit, in a shape that replaces \\
         a swept one or a shape it carries over, where such a path is open (take it with `mr \\
         address` on the successor)"
            .into(),""")
for k in ("K18", "K19"):
    s = (P / "K-green.md").read_text()
    i = s.index(f"#### Edit {k}: ")
    j = s.index("#### Edit ", i + 10)
    block = s[i:j]
    b2 = block.replace("````\n  (b) a member of the new set,", f"````\n{OH}\n{OA}\n  (b) a member of the new set,", 1)
    b2 = b2.replace(f"````\n{OB}\n", f"````\n{NH}\n{NA}\n{NB}\n", 1)
    assert b2.count(NB) == 1 and b2.count(OH) == 1 and b2 != block, k
    (P / "K-green.md").write_text(s[:i] + b2 + s[j:])
rep("K-green.md", "the destination rule's (b) and (c) lines;", "the destination rule's header, (a), (b) and (c) lines (J3-PLAN-OPEN Q9, B+);")
# ---- Q7 (V rows) ----
rep("V-red.md", '''        "--root-letters <L,…>",
        "--held <seats>...",''', '''        "--root-letters <L,…>",
        "--sibling <mr1>",
        "--held <seats>...",''')
rep("V-red.md", '''    v_refused(
        &los_on(&[&n], "ms1@2 --held @0,@7"),
        1,
        &format!(
            "`@7`: card {} has no seat @7; its seats are @0, @1 and @2",
            n.digest
        ),
    );
}
''', '''    v_refused(
        &los_on(&[&n], "ms1@2 --held @0,@7"),
        1,
        &format!(
            "`@7`: card {} has no seat @7; its seats are @0, @1 and @2",
            n.digest
        ),
    );
    // J3-PLAN-OPEN Q2, B: an `mk1@<i>` item, plain and with `--destroyed`.
    for items in ["mk1@7 --held @0", "--destroyed mk1@7 --held @0"] {
        v_refused(
            &los_on(&[&n], items),
            1,
            &format!(
                "`mk1@7`: card {} has no seat @7; its seats are @0, @1 and @2",
                n.digest
            ),
        );
    }
}
''')
s = (P / "V-red.md").read_text()
at = s.index("#### Edit E300:")
new_r = ("#### Edit R303: `crates/mr-cli/tests/fj3_los.rs` (append)\n\n````rust\n\n"
         + fn_text("crates/mr-cli/tests/fj3_los.rs", "fj3_flag_sibling_values") + "````\n\n")
(P / "V-red.md").write_text(s[:at] + new_r + s[at:])
# ---- Q7 (S rows and helpers) ----
rep("S-red.md", """/// one of AT47's lines (spec §5f *AT47*, lines 1 to 10 and the forms of
/// *When no command can be printed*, AT17 and AT76): the "nothing else"
/// check after an AT47 block.""", """/// one of AT47's lines (spec §5f *AT47*, lines 1 to 10 with line 2a, and
/// the forms of *When no command can be printed*, AT17 and AT76): the
/// "nothing else" check after an AT47 block.""")
rep("S-red.md", '''    const STARTS: [&str; 10] = [
        "next:",
        "this card has no path convention: its successor is a full move",
''', '''    const STARTS: [&str; 11] = [
        "next:",
        "this card has no path convention: its successor is a full move",
        "these letters leave out only what the cards given to this run name",
''')
d = dev("crates/mr-cli/tests/fj3_common/mod.rs")
a = d.index("/// Rows `fj3_at47_*` (section S): AT47's line 2a, literal")
b = d.index("/// Row `fj3_at47_room_successor` (section S): AT47's room successor")
rep("S-red.md", "/// Row `fj3_at47_room_successor` (section S): AT47's room successor", d[a:b] + "/// Row `fj3_at47_room_successor` (section S): AT47's room successor")
# the ten rows' blocks: each test function's text as the dev file has it
FNS = ["fj3_at47_chain_flags", "fj3_at47_fate_triggers", "fj3_at47_hn_text", "fj3_at47_hs_text",
       "fj3_at47_part1b_without_root", "fj3_at47_room_successor", "fj3_at47_root_line",
       "fj3_at47_root_line_conditions", "fj3_at47_r_sources", "fj3_at47_text_carry_over"]
base = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts.pre-open-fold")
import subprocess
old_at47 = subprocess.run(["git", "-C", str(DEV), "show", "HEAD:crates/mr-cli/tests/fj3_at47.rs"], capture_output=True, text=True, check=True).stdout
def fn_in(s, name):
    i = s.index(f"\nfn {name}()") + 1
    j = s.find("\n}\n", i) + 3
    return s[i:j]
newd = dev("crates/mr-cli/tests/fj3_at47.rs")
for name in FNS:
    o, n_ = fn_in(old_at47, name), fn_in(newd, name)
    assert o != n_, name
    rep("S-red.md", o, n_)
s = (P / "S-red.md").read_text()
at = s.index("#### Edit E601:")
add = ""
for k, name in ((625, "fj3_at47_sibling_letter"), (626, "fj3_at47_sibling_hint")):
    add += (f"#### Edit R{k}: `crates/mr-cli/tests/fj3_at47.rs` (append)\n\n````rust\n\n"
            + fn_text("crates/mr-cli/tests/fj3_at47.rs", name) + "````\n\n")
(P / "S-red.md").write_text(s[:at] + add + s[at:])
print("port_code: ok")
