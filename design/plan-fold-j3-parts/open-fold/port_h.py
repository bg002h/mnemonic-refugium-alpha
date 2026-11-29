#!/usr/bin/env python3
"""J3-PLAN-OPEN Q8: `fj3_at48_letters_alternatives` (codec row, home H).

At RED `h_letters` must exist for the row to compile, so step 1 appends a
stub to `lost_text.rs` (R920, as R201 does for `openings`) and the row
(R921); step H's H1 no longer appends `h_letters`, and a new edit H4
replaces the stub with it (its doc comment the erratum's words).
"""
import pathlib
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
DEV = pathlib.Path("/scratch/code/shibboleth/mr-j3-fold-dev")

OLD_FN = '''/// §5f *AT48*, \\<letters\\>: "the fewest such seats that, with \\<U\\>, sign a
/// path whose opening is now, in card seats, in the form `member
/// --for-spend`'s shortfall text uses: one set's letters joined as a list,
/// several alternatives joined by " or "" (`letters` the card's seat map).
pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]) -> String {
    alternatives
        .iter()
        .map(|v| {
            let w: Vec<char> = v
                .iter()
                .map(|i| {
                    letters
                        .get(usize::from(*i))
                        .map_or('?', |x| crate::header::letter_char(*x))
                })
                .collect();
            crate::seeds::and_list(&w)
        })
        .collect::<Vec<String>>()
        .join(" or ")
}

'''
NEW_FN = '''/// §5f *AT48*, \\<letters\\>: "the fewest such seats that, with \\<U\\>, sign a
/// path whose opening is now, in card seats": each set's letters joined as
/// a list (§5d's join), and several sets of that fewest size, in ascending
/// order of their card seats, joined by " or " (J3-PLAN-OPEN Q8, A;
/// `letters` the card's seat map).
pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]) -> String {
    alternatives
        .iter()
        .map(|v| {
            let w: Vec<char> = v
                .iter()
                .map(|i| {
                    letters
                        .get(usize::from(*i))
                        .map_or('?', |x| crate::header::letter_char(*x))
                })
                .collect();
            crate::seeds::and_list(&w)
        })
        .collect::<Vec<String>>()
        .join(" or ")
}
'''
STUB = '''
// ---- step 1 (RED): the stub step H replaces (edit H4) ----

/// §5f *AT48*, \\<letters\\> (J3-PLAN-OPEN Q8): a stub at RED, so that the
/// row `fj3_at48_letters_alternatives` compiles and fails; step H's edit H4
/// replaces it.
pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]) -> String {
    let _ = (alternatives, letters);
    String::new()
}
'''

def rep(name, old, new, cnt=1):
    p = P / name
    s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{name}: {s.count(old)} of {old[:80]!r}")
    p.write_text(s.replace(old, new))

rep("H-green.md", OLD_FN, "")
s = (P / "H-green.md").read_text()
i = s.index("#### Edit H3: ")
j = s.index("#### Step 8's run", i)
h4 = ("#### Edit H4: `crates/mr-codec/src/lost_text.rs` (replace)\n\n"
      "````rust\n" + STUB.split("\n", 3)[3] + "````\n\n"
      "````rust\n" + NEW_FN + "````\n\n")
s = s[:j] + h4 + s[j:]
(P / "H-green.md").write_text(s)
# the row, as the dev worktree has it
d = (DEV / "crates/mr-cli/tests/fj3_lost.rs").read_text()
a = d.index("/// TRACE `fj3_at48_letters_alternatives`")
row = d[a:]
s = (P / "H-red.md").read_text()
add = ("\n#### Edit R920: `crates/mr-codec/src/lost_text.rs` (append)\n\n````rust" + STUB + "````\n\n"
       "#### Edit R921: `crates/mr-cli/tests/fj3_lost.rs` (append)\n\n````rust\n\n" + row + "````\n")
s = s.rstrip("\n") + "\n" + add
(P / "H-red.md").write_text(s)
print("port_h: ok")
