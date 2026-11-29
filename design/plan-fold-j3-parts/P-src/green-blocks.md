#### Edit P1: `scripts/fold-i-clean-procedures.py` (replace)

````python
pages*, plan `design/PLAN_build_fold-j2.md` step P):
````

````python
pages*, plan `design/PLAN_build_fold-j2.md` step P; spec §5f *`mr
procedure`: J3's pages*, plan `design/PLAN_build_fold-j3.md` step P):
````

#### Edit P2: `scripts/fold-i-clean-procedures.py` (replace)

````python
before "### 5f."): each page is the bullet "- **<title>** (…), body:"
````

````python
before "### 5f."), then "Something is lost or stolen: first steps", "A
seed plate or signer is stolen", "The root plate is stolen", "A card
copy or an mk1 plate copy is lost or stolen", "A lost item, kept as
lost", "An heir finds a chain in the kit" and "The journal: first pages"
from SPEC's §5f (from the line "### 5f." to the line before "## 6."):
each page is the bullet "- **<title>** (…), body:"
````

#### Edit P3: `scripts/fold-i-clean-procedures.py` (replace)

````python
double-quoted). It writes the six (title, body) pairs to FILE as a Rust array
````

````python
double-quoted). "Replacing a seat" takes §5f's one rewording of a §5e
page (§5f *What J3 changes in §5c, §5d, §5e, §7 and §7a*, item 2): the
parenthesis that item quotes after "its parenthesis" (matched with each
run of whitespace as any run of whitespace, exactly once in the page) is
replaced by the one it quotes after "reads instead", with the line breaks
§5f gives it (indent removed). It writes the thirteen (title, body) pairs to FILE as a Rust array
````

#### Edit P4: `scripts/fold-i-clean-procedures.py` (replace)

````python
page that is missing, has no paragraph, or holds `"####` is an error
(exit 1).
````

````python
page that is missing, has no paragraph, or holds `"####`, and item 2
or its parenthesis not found exactly once, are each an error (exit 1).
````

#### Edit P5: `scripts/fold-i-clean-procedures.py` (replace)

````python
    ("5e", "A new set when letters run out"),
]
# Each section's lines run from its heading to the line before the next's.
SECTION_END = {"5d": "### 5e. ", "5e": "### 5f. "}
````

````python
    ("5e", "A new set when letters run out"),
    ("5f", "Something is lost or stolen: first steps"),
    ("5f", "A seed plate or signer is stolen"), ("5f", "The root plate is stolen"),
    ("5f", "A card copy or an mk1 plate copy is lost or stolen"),
    ("5f", "A lost item, kept as lost"), ("5f", "An heir finds a chain in the kit"),
    ("5f", "The journal: first pages"),
]
# Each section's lines run from its heading to the line before the next's.
SECTION_END = {"5d": "### 5e. ", "5e": "### 5f. ", "5f": "## 6. "}
# Spec §5f *What J3 changes in §5c, §5d, §5e, §7 and §7a*, item 2: the one
# §5e page J3 rewords, and the item's first line.
J3_REWORDED = "Replacing a seat"
J3_ITEM_2 = '2. §5e, page "Replacing a seat", first paragraph: its parenthesis'


def j3_item_2(lines):
    """(old, new) of §5f *What J3 changes*, item 2: the parenthesis it
    quotes after "its parenthesis" and the one after "reads instead", each
    with the item's line breaks (indent removed); None when the item or
    either quote is not found exactly once."""
    at = [i for i, l in enumerate(lines) if l.startswith(J3_ITEM_2)]
    if len(at) != 1:
        return None
    end = next((i for i in range(at[0] + 1, len(lines)) if lines[i].startswith("3. ")), None)
    if end is None:
        return None
    text = "\n".join(l.strip() for l in lines[at[0]:end])
    m = re.findall(r'its parenthesis\s+"(\(.*?\))" reads instead\s+"(\(.*?\))" \(design note AT78',
                   text, re.S)
    return m[0] if len(m) == 1 else None
````

#### Edit P6: `scripts/fold-i-clean-procedures.py` (replace)

````python
    """The fold J pages of SPEC's §5d and §5e, written to OUT (see the
    module doc)."""
    lines = open(spec, encoding="utf-8").read().split("\n")
    pairs, shown = [], []
````

````python
    """The fold J pages of SPEC's §5d, §5e and §5f, written to OUT (see
    the module doc)."""
    lines = open(spec, encoding="utf-8").read().split("\n")
    item_2 = j3_item_2(lines)
    if item_2 is None:
        sys.stderr.write("fold-j: §5f *What J3 changes*, item 2: its two parentheses not found\n")
        return 1
    pairs, shown = [], []
````

#### Edit P7: `scripts/fold-i-clean-procedures.py` (replace)

````python
        body = "\n\n".join(paras).replace("--seeds THEIR_SEEDS", '--seeds "THEIR_SEEDS"')
````

````python
        body = "\n\n".join(paras).replace("--seeds THEIR_SEEDS", '--seeds "THEIR_SEEDS"')
        if title == J3_REWORDED:
            old, new = item_2
            pat = r"\s+".join(re.escape(w) for w in old.split())
            if len(re.findall(pat, body)) != 1:
                sys.stderr.write(f"fold-j: page {title!r}: §5f item 2's parenthesis not found once\n")
                return 1
            body = re.sub(pat, lambda _: new, body)
````

#### Edit P8: `crates/mr-codec/src/error.rs` (replace)

````rust
/// (spec §5e *`mr procedure`: J2's pages*). Generated from the spec's §5d
/// and §5e by `scripts/fold-i-clean-procedures.py --fold-j`; `mr --help`
/// prints them after the thirteen sections ([`help_procedures`]) and
/// `mr procedure` lists them last ([`procedure_pages`]).
pub const FOLD_J_PAGES: [(&str, &str); 6] = include!("fold_j_pages.in");
````

````rust
/// (spec §5e *`mr procedure`: J2's pages*, "Replacing a seat" with the
/// parenthesis spec §5f *What J3 changes*, item 2, rewords), then
/// "Something is lost or stolen: first steps", "A seed plate or signer is
/// stolen", "The root plate is stolen", "A card copy or an mk1 plate copy
/// is lost or stolen", "A lost item, kept as lost", "An heir finds a chain
/// in the kit" and "The journal: first pages" (spec §5f *`mr procedure`:
/// J3's pages*). Generated from the spec's §5d, §5e and §5f by
/// `scripts/fold-i-clean-procedures.py --fold-j`; `mr --help` prints them
/// after the thirteen sections ([`help_procedures`]) and `mr procedure`
/// lists them last ([`procedure_pages`]).
pub const FOLD_J_PAGES: [(&str, &str); 13] = include!("fold_j_pages.in");
````

#### Edit P9: `crates/mr-codec/src/error.rs` (replace)

````rust
/// six [`FOLD_J_PAGES`], each its name, a blank line, its body, the
````

````rust
/// thirteen [`FOLD_J_PAGES`], each its name, a blank line, its body, the
````

#### Edit P10: `crates/mr-codec/src/root_procedures.in` (replace)

````
// amends* give them; plan design/PLAN_build_fold-j2.md step P): do not edit.
````

````
// amends* give them; plan design/PLAN_build_fold-j2.md step P), then fold J slice
// J3's three (spec §5c as §5f *Texts J3 retires* gives them: "Restoring from the
// root plate"'s **When** line, "Later cards" without its last sentence, "A
// forgotten passphrase"; plan design/PLAN_build_fold-j3.md step P): do not edit.
````

#### Edit P11: `crates/mr-codec/src/root_procedures.in` (replace)

````
this route: a later version of `mr`), your kit intact. Also whenever a text names "the
````

````
this route: `mr procedure a-seed-plate-or-signer-is-stolen`), your kit intact. Also whenever a text names "the
````

#### Edit P12: `crates/mr-codec/src/root_procedures.in` (replace)

````
to 2) or by their keys; wipe as step 5 once the words are used. Loss
and theft are a later version of `mr`'s."####),
````

````
to 2) or by their keys; wipe as step 5 once the words are used."####),
````

#### Edit P13: `crates/mr-codec/src/root_procedures.in` (replace)

````
    ("A forgotten passphrase", r####"**The root's passphrase.** Nothing can recover it, not `mr`, not a plate,
````

````
    ("A forgotten passphrase", r####"The root's passphrase covers every seed this root makes, together.
Forget it and the root plate backs none of them; your signers still
spend. If it is forgotten, run `mr lost-or-stolen` with every card in
your kit (the live card as the card, each other with `--card`) and
`--destroyed root`: a root without its passphrase backs nothing, like a
burned one.

**The root's passphrase.** Nothing can recover it, not `mr`, not a plate,
````

#### Edit P14: `crates/mr-codec/src/root_procedures.in` (replace)

````
deposit nothing more to this card's shapes; make a new backup before a
signer fails. New seeds and a new seed set are a later version of `mr`'s: this release has
no designed route for that new backup.
````

````
deposit nothing more to this card's shapes; make a new backup now,
before a signer fails, by one of two routes, (a) where a signer shows
its seed's words, else (b): (a) engrave an ordinary ms1 plate of each
root-made seed from its signer (`ms encode --phrase -`), and keep the
root plate while any card of this set uses a seed it made; (b) make a
successor replacing each root-made seat (`mr procedure
replacing-a-seat`) and sweep, while the signers still work. Keep the
old root plate apart afterwards, on the journal's "Retired material"
page: the yearly scan with every card of this set still finds a late
deposit to a seed it made. Write the route in the journal.
````

#### Edit P15: `crates/mr-codec/src/root_procedures.in` (replace)

````
  procedure; on a card made with `--root`, a move to a new seed set is
  a later version of `mr`'s), never powering it off or updating it meanwhile, and deposit
````

````
  procedure; on a card made with `--root`, a successor replacing this
  seat: `mr procedure replacing-a-seat`), never powering it off or updating it meanwhile, and deposit
````

#### Edit P16: `crates/mr-cli/tests/fh_items.rs` (replace)

````rust
#[ignore = "owed-to-build: mr-fold-j3-build (J3 §5c help text)"]
fn fh_1_help_prints_the_procedure_word_for_word() {
````

````rust
fn fh_1_help_prints_the_procedure_word_for_word() {
````

#### Edit P17: `crates/mr-cli/tests/fi10_pointer.rs` (replace)

````rust
#[ignore = "owed-to-build: mr-fold-j3-build (J3 §5c help text)"]
fn fi_help_prints_the_thirteen_procedures_word_for_word() {
````

````rust
fn fi_help_prints_the_thirteen_procedures_word_for_word() {
````
