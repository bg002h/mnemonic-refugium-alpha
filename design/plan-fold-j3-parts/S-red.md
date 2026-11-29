# Section S: RED blocks (step 1)

Rows of section S, all in `crates/mr-cli/tests/fj3_at47.rs` (row table:
author S, home S), one append block per row, R601 to R624, in this
order: TRACE's 16 rows (R601 to R616: `fj3_at47_text_carry_over`,
`fj3_at47_runs_carry_over`, `fj3_at47_hk_text`, `fj3_at47_hk_runs`,
`fj3_at47_hs_text`, `fj3_at47_hs_runs`, `fj3_at47_hn_text`,
`fj3_at47_hn_runs`, `fj3_at47_root_line`, `fj3_at47_root_line_runs`,
`fj3_at47_part1b_without_root`, `fj3_at47_room_successor`,
`fj3_at47_letters_short`, `fj3_at47_at7_form`, `fj3_at47_check3_form`,
`fj3_recipe_hot_command`), then the eight rows this section adds (R617
to R624, each also in `S-planowned.md`, homed S: `fj3_at47_r_sources`,
`fj3_at47_fate_triggers`, `fj3_at47_root_line_conditions`,
`fj3_at47_chain_flags`, `fj3_at47_hk_runs_retire_child`,
`fj3_at47_letters_short_new_parent`, `fj3_at47_addendum_form`,
`fj3_at47_root_line_hot_parent`; the lead adds each to `rows.md`, file
`fj3_at47.rs`, home S, author S). R601 opens the file's section heading.
R600 appends the section's helpers and literals to `fj3_common` (each
with a `///` line naming its rows, each name prefixed `s_` or `S_`).
E601 and E602 fix TRACE's `root_with_letters("C,E")` (row
`fj3_at47_root_line_runs` and the fixture line R.C and R.E read):
`fj2_common::root_with_letters` takes the letters without commas (its
first statement asserts each character is B … P), so the call as TRACE
writes it panics ("a mask letter: ,", measured); the row runs
`root_with_letters("CE")`, whose own assertion checks "this root makes
letters C and E".

Every expected text is a literal from its TRACE row (or, for a new row,
from `S-planowned.md`'s row), `<x>` filled from the fixtures (a digest,
set id or strings of a `Made`, a record from `rec`/`arec`/`wrec`, the
letters of `hot_letters`, `xa` and `letter_of`); no row calls
`mr_codec::lost_text` or `mr_codec::chain_text`. Each "(run what you
print)" row takes the command from the run's own stdout (the backtick
pair opening "`mr create --supersedes ", `s_command`), splits it with
`fj1_common::shell_words`, fills KEY, WORD1, `<file>` and "…" as the row
says (`s_fill`, `fj2_common::fill_composed`), and runs it; the recipe row
reads its command from the spec's §7a line. AT47's lines are pinned
exactly and in order (`s_block_is`) as AT47's block (`s_after_next`):
the lines after the one "next:" up to, not including, the first line
that is not one of AT47's by `s_is_at47_line` (each AT47 line's opening
words: lines 2 to 10, AT76, AT17 and the three no-command forms). So
"nothing else" holds, and the later items (AT48, the older-epoch and
"E and S" lines, AT49, AT50, AT51), none of which opens like an AT47
line, end the block (lead's trial replay, fixed in R600: the block had
read to the end of stdout).

At RED every row fails: `mr lost-or-stolen` is clap's "unrecognized
subcommand" (exit 2) and every row first asserts exit 0. At step S's
base (the stub `at47`) every row fails too (measured: 24 of 24). Two
rows end with a leg that steps O prints: `fj3_at47_text_carry_over`
("after AT46": the line before "next:" begins "journal: ") and
`fj3_at47_hn_text` ("AT40 names E"); in a worktree without step O they
fail at that last leg only (measured, `S-green.md` *Machine checks*).

#### Edit R600: `crates/mr-cli/tests/fj3_common/mod.rs` (append)

````rust

// ---- section S's helpers (plan step 1, section S) --------------------------

/// Rows `fj3_at47_*`, `fj3_recipe_hot_command` (section S): whether `l` is
/// one of AT47's lines (spec §5f *AT47*, lines 1 to 10 with line 2a, and
/// the forms of *When no command can be printed*, AT17 and AT76): the
/// "nothing else" check after an AT47 block.
pub fn s_is_at47_line(l: &str) -> bool {
    const STARTS: [&str; 11] = [
        "next:",
        "this card has no path convention: its successor is a full move",
        "these letters leave out only what the cards given to this run name",
        "the hot seat's new parent seed, which fills no seat: ",
        "load each new seed's words on a clean signer",
        "then run this",
        "Or, to give seats ",
        "if a root made any seed of this set, add `--root-letters`",
        "no letter is free for ",
        "this chain fails a chain-wide check (above)",
        "two successors of card ",
    ];
    STARTS.iter().any(|s| l.starts_with(s))
        || (l.starts_with("seat @")
            && (l.contains(": fresh letter ")
                || l.contains(": export its key at ")
                || l.contains(" is the hot seat")))
        || (l.starts_with("card ") && l.contains(" is an addendum of set "))
}

/// Rows `fj3_at47_*` (section S): AT47's block, the lines after stdout's
/// one "next:" line (asserted once) up to, not including, the first line
/// that is not one of AT47's ([`s_is_at47_line`]): the later items (AT48,
/// the older-epoch and "E and S" lines, AT49, AT50, AT51) end it.
pub fn s_after_next(o: &Output) -> Vec<String> {
    let ls = out_lines(o);
    let at: Vec<usize> = (0..ls.len()).filter(|&k| ls[k] == "next:").collect();
    assert_eq!(at.len(), 1, "one \"next:\" line in:\n{}", out(o));
    ls[at[0] + 1..]
        .iter()
        .take_while(|l| s_is_at47_line(l))
        .cloned()
        .collect()
}

/// Rows `fj3_at47_*` (section S): asserts AT47's block ([`s_after_next`])
/// is exactly `want`, in order: no AT47 line missing, none extra.
pub fn s_block_is(o: &Output, want: &[String]) {
    assert_eq!(s_after_next(o), want, "AT47's lines in:\n{}", out(o));
}

/// Rows `fj3_at47_*` (section S): the AT47 command line of `o`'s stdout
/// (the one line beginning "then run this"), asserted once.
pub fn s_command_line(o: &Output) -> String {
    let ls: Vec<String> = out_lines(o)
        .into_iter()
        .filter(|l| l.starts_with("then run this"))
        .collect();
    assert_eq!(ls.len(), 1, "one command line in:\n{}", out(o));
    ls[0].clone()
}

/// Rows `fj3_at47_*_runs`, `fj3_at47_room_successor` (section S): the
/// words of the command AT47 printed (its backtick pair opening "`mr
/// create --supersedes "), split by `fj1_common::shell_words`, without
/// "mr" (run what you print).
pub fn s_command(o: &Output) -> Vec<String> {
    crate::fj1_common::span_args(&s_command_line(o), "mr create --supersedes ")
}

/// Rows `fj3_at47_hk_runs`, `fj3_at47_hk_runs_retire_child` (section S):
/// `words` with the consecutive pair `pair` replaced by `with` (asserted
/// once).
pub fn s_swap_pair(words: &[String], pair: [&str; 2], with: &[String]) -> Vec<String> {
    let at: Vec<usize> = (0..words.len().saturating_sub(1))
        .filter(|&k| words[k] == pair[0] && words[k + 1] == pair[1])
        .collect();
    assert_eq!(at.len(), 1, "{pair:?} once in {words:?}");
    let mut v = words[..at[0]].to_vec();
    v.extend(with.iter().cloned());
    v.extend(words[at[0] + 2..].iter().cloned());
    v
}

/// Rows `fj3_at47_*_runs` (section S): a printed command's words with
/// each `@<i>=KEY` and `@<i>=WORD1` filled from `keys` and `word1s` (seat,
/// value), `<file>` by `file` and "…" by `rest`
/// (`fj2_common::fill_composed`).
pub fn s_fill(
    words: &[String],
    keys: &[(u8, String)],
    word1s: &[(u8, String)],
    file: &str,
    rest: &[String],
) -> Vec<String> {
    let k: std::collections::BTreeMap<u8, String> = keys.iter().cloned().collect();
    let w: std::collections::BTreeMap<u8, String> = word1s.iter().cloned().collect();
    crate::fj2_common::fill_composed(words, &k, &w, file, rest)
}

/// Rows `fj3_at47_*_runs` (section S): "…" as a row writes it: `pre` (the
/// row's `--seeds`/`--keys` values, as given), the `--role` values `rs`,
/// `--no-other-cards-on-these-paths`, `post` (e.g. `--hot-cold-seed`), then
/// the tip.
pub fn s_rest(pre: &[String], rs: &[&str], post: &[&str]) -> Vec<String> {
    let mut v = pre.to_vec();
    v.extend(crate::fj1_common::roles(rs));
    v.extend(crate::fj1_common::s(post));
    v.push("--no-other-cards-on-these-paths".to_owned());
    v.extend(tip_args("testnet"));
    v
}

/// Rows `fj3_at47_*_runs` (section S): runs a filled command (first word
/// "create") with `stdin` (`fj1_common::DEVICE` unless a root is read).
pub fn s_run(words: &[String], stdin: &str) -> Output {
    crate::fj2_common::run_words(words, stdin)
}

/// Row `fj3_at47_root_line_conditions` (section S): RN with three addenda
/// whose new seats @2 … @13 take letters C, E, F, G, H, I, J, K, L, M, N and
/// O, four per addendum (`fj1_common::grow_chain`), so that the cards given
/// leave only A and P free.
pub fn s_rn_chain(rn: &Made) -> Vec<Made> {
    let free = ['C', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O'];
    let groups: Vec<(usize, Vec<(char, u8)>)> = (0..3)
        .map(|g| {
            (
                4,
                (0..4)
                    .map(|k| (free[g * 4 + k], (2 + g * 4 + k) as u8))
                    .collect(),
            )
        })
        .collect();
    crate::fj1_common::grow_chain(
        rn,
        &["alice=creator:B,D,C,E,F,G,H,I,J,K,L,M,N,O", "bob=heir:D"],
        &groups,
    )
}

/// Row `fj3_at47_letters_short_new_parent` (section S): HS with three
/// addenda whose new seats @3 … @14 take every letter HS does not name
/// (`fj2_common::hs16_new_parent_args`' chain), so no letter is free.
pub fn s_hs_chain(hs: &Made) -> Vec<Made> {
    let y0 = crate::fj1_common::hot_children().2;
    let named = [1u8, 3, 4, y0.letter()];
    let free: Vec<char> = (0..16u8)
        .filter(|l| !named.contains(l))
        .map(mr_codec::header::letter_char)
        .collect();
    assert_eq!(free.len(), 12, "HS names four letters");
    let rs_text = [
        format!(
            "alice=creator:B,D,E,{}",
            free.iter()
                .map(char::to_string)
                .collect::<Vec<_>>()
                .join(",")
        ),
        "bob=heir:D".to_owned(),
    ];
    let rs: Vec<&str> = rs_text.iter().map(String::as_str).collect();
    let groups: Vec<(usize, Vec<(char, u8)>)> = (0..3)
        .map(|g| {
            (
                4,
                (0..4)
                    .map(|k| (free[g * 4 + k], (3 + g * 4 + k) as u8))
                    .collect(),
            )
        })
        .collect();
    crate::fj1_common::grow_chain(hs, &rs, &groups)
}

/// Rows `fj3_at47_*` (section S): AT47's line 5, literal (TRACE
/// `fj3_at47_text_carry_over`).
pub const S_LOAD_LIT: &str = "load each new seed's words on a clean signer (never one that was at the scene); `mr` never derives a cold seat's key from words";

/// Rows `fj3_at47_*` (section S): AT47's line 8 prefix with part 4,
/// literal (TRACE `fj3_at47_text_carry_over`).
pub const S_RUN_KEYS_LIT: &str = "then run this, KEY each seat's key exported as above and WORD1 its new seed's first word (a seed you hold may also go in `--seeds`): ";

/// Rows `fj3_at47_*` (section S): AT47's consent clause, literal, with its
/// leading space (TRACE `fj3_at47_text_carry_over`).
pub const S_CONSENT_LIT: &str = " (… also takes every consent flag, such as `--hot-cold-seed`, that a card of this set was made with, as its kit notes list them; the successor checks its shapes at its own tip, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)";

/// Rows `fj3_at47_*` (section S): AT47's line 10, literal (spec §5f
/// *AT47*, line 10; TRACE `fj3_at47_text_carry_over`'s "line 10").
pub const S_HINT_LIT: &str = "if a root made any seed of this set, add `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) after `--no-other-addenda` or the last `--card`: `create` then prints the root's move check, which runs before the card is engraved";

/// Rows `fj3_at47_*` (section S): AT47's line 2a, literal (spec §5f
/// *AT47*, line 2a; J3-PLAN-OPEN Q7, C+).
pub const S_SIBLING_HINT_LIT: &str = "these letters leave out only what the cards given to this run name: if you have another mr1 card on these origin paths (one the command below takes as `--sibling`), run this again with each such mr1 card as `--sibling` before you make any seed; an md1 card names no letter: give it to the command below only";

/// Fixture SB (TRACE; J3-PLAN-OPEN Q7, C+): a first card of another set on
/// N's origin paths, letters A and K (`--seat-map A,K` over J1's template,
/// keys A0r0 and K1r0, role alice=creator:A,K), made with `--sibling N`.
pub fn sb(n: &Made) -> Made {
    let mut v = s(&[
        "--shapes",
        &shapes(&[crate::root_fixtures::J1_TEMPLATE]),
        "--seat-map",
        "A,K",
        "--keys",
    ]);
    v.extend([key('A', 0, 0), key('K', 1, 0)]);
    v.extend(roles(&["alice=creator:A,K"]));
    v.extend(s(&["--sibling", &n.value()]));
    create(&v)
}

/// Row `fj3_at47_room_successor` (section S): AT47's room successor
/// `<file>` clause, literal, with its leading comma (TRACE).
pub const S_FILE_LIT: &str = ", <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats); a room successor takes every shape from <file>, and one left out is dropped";

/// Rows `fj3_at47_*` (section S): AT47's line 3 for seat `i` and letter
/// `l` whose BIP-39 words run `first` … `last` (AT16's one-letter form,
/// literal as TRACE writes it).
pub fn s_seat_line(i: u8, l: char, first: &str, last: &str) -> String {
    format!(
        "seat @{i}: fresh letter {l}: choose word 1 from {l}'s words ({first} … {last}), and dice or pills for the rest"
    )
}

/// Rows `fj3_at47_*` (section S): AT76 for seat `i`, letter `l`, at
/// `path` (literal as TRACE writes it).
pub fn s_export(i: u8, l: char, path: &str) -> String {
    format!("seat @{i} (letter {l}): export its key at {path}")
}

/// Rows `fj3_at47_hk_text`, `fj3_recipe_hot_command` (section S): the
/// H-K hot line on HN (TRACE `fj3_at47_hk_text`), `j` the live hot
/// entry's index.
pub fn s_hk_line_hn(j: u32) -> String {
    format!(
        "seat @2 is the hot seat: the successor takes the next hot child of B, above index {j}, the stolen child's, with seed B in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes|no`, and `--hot-parent-fp <fp>`, seed B's master fingerprint; give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too; `--retire-child B/24/I` below names one other child of B, I its index: give it once for each other child your kit notes list on the stolen device's line and on the line of each device or backup synced with it, and leave it out when they list none"
    )
}
````

#### Edit R601: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

// ---- section S's rows: AT47, the successor command -------------------------

#[test]
fn fj3_at47_text_carry_over() {
    // TRACE: N, `ms1@2 --held @0`: after AT46, the lines "next:", the seat
    // line, line 5, AT76, the command line with the consent clause, and
    // line 10.
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            s_seat_line(2, 'A', "abandon", "avocado"),
            S_LOAD_LIT.to_owned(),
            s_export(2, 'A', "m/270028'/1'/34'"),
            format!(
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …`{S_CONSENT_LIT}",
                printed_value(&n)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    // "after AT46": the line before "next:" is AT46's journal line (step O).
    let ls = out_lines(&o);
    let at = ls.iter().position(|l| l == "next:").expect("next:");
    assert!(
        at > 0 && ls[at - 1].starts_with("journal: "),
        "AT47 right after AT46:\n{}",
        out(&o)
    );
}
````

#### Edit R602: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_runs_carry_over() {
    // TRACE: (run what you print) the command of `fj3_at47_text_carry_over`
    // with KEY = A2r1, WORD1 = A1 and "…" = `--keys @0=B0r0 @1=C1r0 --role
    // alice=creator:B --role bob=heir:C --role carol=cosigner:A
    // --hot-cold-seed --no-other-cards-on-these-paths --height H --time T`:
    // exit 0, AT77, AT9 for shape 0, AT8 for shape 1; without
    // `--hot-cold-seed`: exit 1, refused naming it, no card.
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    let w = s_command(&o);
    let pre = vec!["--keys".to_owned(), key('B', 0, 0), key('C', 1, 0)];
    let rs = ["alice=creator:B", "bob=heir:C", "carol=cosigner:A"];
    let filled = |post: &[&str]| {
        s_fill(
            &w,
            &[(2, arec(2, 1))],
            &[(2, aword1(2))],
            "",
            &s_rest(&pre, &rs, post),
        )
    };
    let made = s_run(&filled(&["--hot-cold-seed"]), DEVICE);
    exit(&made, 0);
    let t = out(&made);
    has_line(
        &t,
        "seat @2: letter A replaces F, round 1: a new seed (seed replacement)",
    );
    let at9_end = format!("): replaces shape 0 of card {}: sweep its funds", n.digest);
    assert!(
        t.lines()
            .any(|l| l.starts_with("shape 0 (id ") && l.ends_with(&at9_end)),
        "AT9 for shape 0:\n{t}"
    );
    has_line(
        &t,
        &format!(
            "shape 1 (id {}): carried over, same addresses as card {}",
            ids(&n)[1],
            n.digest
        ),
    );
    let refused = s_run(&filled(&[]), DEVICE);
    exit(&refused, 1);
    holds(&err(&refused), "`--hot-cold-seed`");
    lacks(&out(&refused), "card digest:");
}
````

#### Edit R603: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_hk_text() {
    // TRACE: HN, `hot --held @0,@1`: no line 3 to 6; the H-K hot line; the
    // command with `--retire-child B/24/I`; no AT48.
    let hn = hn();
    let o = los_on(&[&hn], "hot --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            s_hk_line_hn(0),
            format!(
                "then run this: `mr create --supersedes {} --no-other-addenda --network testnet --replace @2 --hot-child B:24 --retire-child B/24/I …`{S_CONSENT_LIT}",
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    // No AT48 (@0 signs shape 1's B path now; step H).
    assert!(
        !out_lines(&o)
            .iter()
            .any(|l| l.starts_with("you can sweep ") || l.starts_with("you cannot sweep ")),
        "no AT48:\n{}",
        out(&o)
    );
}
````

#### Edit R604: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_hk_runs() {
    // TRACE: (run what you print) `fj3_at47_hk_text`'s command with
    // `--retire-child B/24/I` left out and "…" = `--seeds "<seed B's words>"
    // --keys @0=B0r0 @1=D1r0 --role alice=creator:B,D --role bob=heir:D
    // --no-other-cards-on-these-paths --height H --time T`: exit 0, AT77's
    // hot form for child 24/1.
    let hn = hn();
    let (x0, x1, _) = hot_letters();
    let o = los_on(&[&hn], "hot --held @0,@1");
    exit(&o, 0);
    let w = s_swap_pair(&s_command(&o), ["--retire-child", "B/24/I"], &[]);
    let pre = vec![
        "--seeds".to_owned(),
        words('B', 0),
        "--keys".to_owned(),
        key('B', 0, 0),
        key('D', 1, 0),
    ];
    let made = s_run(
        &s_fill(&w, &[], &[], "", &s_rest(&pre, &HN_ROLES, &[])),
        DEVICE,
    );
    exit(&made, 0);
    has_line(
        &out(&made),
        &format!(
            "seat @2 (hot): child 24/1 of B (letter {x1}) replaces child 24/0 of B (letter {x0}), round 1: a new child of the same parent"
        ),
    );
}
````

#### Edit R605: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_hs_text() {
    // TRACE: HN, `signer@0 --held @1`: the seat line for @0 (letter A),
    // line 5, AT76 for @0, the H-S hot line and the command.
    let hn = hn();
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            s_seat_line(0, 'A', "abandon", "avocado"),
            S_LOAD_LIT.to_owned(),
            s_export(0, 'A', "m/270028'/1'/32'"),
            "seat @2 is the hot seat and its parent B (seat @0) is replaced: the successor takes a first hot child of A, seat @0's new seed, never another child of B, with seed A in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34'), `--hot-parent-passphrase yes|no` and `--hot-parent-fp FP`, FP seed A's master fingerprint".to_owned(),
            format!(
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --hot-child A:24 --first-hot-child A …`{S_CONSENT_LIT}",
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
}
````

#### Edit R606: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_hs_runs() {
    // TRACE: (run what you print) `fj3_at47_hs_text`'s command with KEY =
    // A0r1, WORD1 = A1 and "…" = `--seeds "<seed A's words>" --keys
    // @1=D1r0 --role alice=creator:A,D --role bob=heir:D
    // --no-other-cards-on-these-paths --height H --time T`: exit 0; AT77
    // for @0 and the hot seat's.
    let hn = hn();
    let (x0, _, _) = hot_letters();
    let xa = xa();
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    let pre = vec![
        "--seeds".to_owned(),
        awords(0),
        "--keys".to_owned(),
        key('D', 1, 0),
    ];
    let made = s_run(
        &s_fill(
            &s_command(&o),
            &[(0, arec(0, 1))],
            &[(0, aword1(0))],
            "",
            &s_rest(&pre, &["alice=creator:A,D", "bob=heir:D"], &[]),
        ),
        DEVICE,
    );
    exit(&made, 0);
    let t = out(&made);
    has_line(
        &t,
        "seat @0: letter A replaces B, round 1: a new seed (seed replacement)",
    );
    has_line(
        &t,
        &format!(
            "seat @2 (hot): child 24/0 of A (letter {xa}) replaces child 24/0 of B (letter {x0}), round 1: a child of seat @0's new seed"
        ),
    );
}
````

#### Edit R607: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_hn_text() {
    // TRACE: HS, `signer@E --held @0,@1`: line 4 (letter A), line 5, no
    // AT76, the H-N hot line, the command; AT40 names E.
    let hs = hs();
    let o = los_on(&[&hs], "signer@E --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            "the hot seat's new parent seed, which fills no seat: fresh letter A: choose word 1 from A's words (abandon … avocado), and dice or pills for the rest; list it in your creator role".to_owned(),
            S_LOAD_LIT.to_owned(),
            "seat @2 is the hot seat and its parent E, which fills no seat, is replaced: the successor takes a first hot child of the new parent seed A, never another child of E, with seed A in `--seeds`, listed in your creator role, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes|no`".to_owned(),
            format!(
                "then run this: `mr create --supersedes {} --no-other-addenda --network testnet --replace @2 --hot-child A:24 --first-hot-child A …`{S_CONSENT_LIT}",
                printed_value(&hs)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    // AT40 names E (step O).
    assert!(
        out_lines(&o)
            .iter()
            .any(|l| l.starts_with("your hot wallet's seed is a child of E")),
        "AT40 names E:\n{}",
        out(&o)
    );
}
````

#### Edit R608: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_hn_runs() {
    // TRACE: (run what you print) `fj3_at47_hn_text`'s command with "…" =
    // `--seeds "<seed A's words>" --keys @0=B0r0 @1=D1r0 --role
    // alice=creator:B,D,A --role bob=heir:D --no-other-cards-on-these-paths
    // --height H --time T`: exit 0; AT77's hot form for the new parent.
    let hs = hs();
    let (_, _, y0) = hot_letters();
    let xa = xa();
    let o = los_on(&[&hs], "signer@E --held @0,@1");
    exit(&o, 0);
    let pre = vec![
        "--seeds".to_owned(),
        awords(0),
        "--keys".to_owned(),
        key('B', 0, 0),
        key('D', 1, 0),
    ];
    let made = s_run(
        &s_fill(
            &s_command(&o),
            &[],
            &[],
            "",
            &s_rest(&pre, &["alice=creator:B,D,A", "bob=heir:D"], &[]),
        ),
        DEVICE,
    );
    exit(&made, 0);
    has_line(
        &out(&made),
        &format!(
            "seat @2 (hot): child 24/0 of A (letter {xa}) replaces child 24/0 of E (letter {y0}), round 1: a child of the new parent seed"
        ),
    );
}
````

#### Edit R609: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_root_line() {
    // TRACE: RN, `root --root-letters B,D --held @0`: the seat lines for @0
    // (C) and @1 (E), line 5, AT76 for both, the command with part 1b and
    // the consent clause, then the root line; no line 10.
    let rn = rn();
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            s_seat_line(0, 'C', "cactus", "copper"),
            s_seat_line(1, 'E', "divorce", "exit"),
            S_LOAD_LIT.to_owned(),
            s_export(0, 'C', "m/270028'/1'/32'"),
            s_export(1, 'E', "m/270028'/1'/33'"),
            format!(
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --root-letters B,D --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @1 --keys @1=KEY --word1 @1=WORD1 …`{S_CONSENT_LIT}",
                printed_value(&rn)
            ),
            "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters C and E, and run the same command with `--root - --root-first-card --seat-map C,E` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned(),
        ],
    );
    lacks(&out(&o), S_HINT_LIT);
}
````

#### Edit R610: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_root_line_runs() {
    // TRACE: (run what you print) `fj3_at47_root_line`'s command with KEY =
    // C0r1 and E1r1, WORD1 = C1 and E1, "…" = `--role alice=creator:C,E
    // --role bob=heir:E --no-other-cards-on-these-paths --height H --time
    // T`: exit 0; then the root line's form: its flags added after
    // `--root-letters B,D`, KEY = R.C0r1 and R.E1r1, WORD1 = R.C1 and
    // R.E1, stdin `root_with_letters("C,E")`'s words: exit 0.
    let rn = rn();
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    let w = s_command(&o);
    let rest = s_rest(&[], &["alice=creator:C,E", "bob=heir:E"], &[]);
    let made = s_run(
        &s_fill(
            &w,
            &[(0, rec('C', 0, 1)), (1, rec('E', 1, 1))],
            &[(0, word1('C', 0)), (1, word1('E', 1))],
            "",
            &rest,
        ),
        DEVICE,
    );
    exit(&made, 0);
    // The root line's form: the flags of its first backtick pair, added
    // after `--root-letters B,D`.
    let line = out_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("Or, to give seats "))
        .expect("the root line");
    let flags = shell_words(&backticked(&line, "--root - "));
    let mut with = s(&["--root-letters", "B,D"]);
    with.extend(flags);
    let w2 = s_swap_pair(&w, ["--root-letters", "B,D"], &with);
    // `fj2_common::root_with_letters` takes the letters without commas
    // (TRACE's `root_with_letters("C,E")`; plan edit E601).
    let rw = root_with_letters("CE");
    let made = s_run(
        &s_fill(
            &w2,
            &[(0, wrec(&rw, 'C', 0, 1)), (1, wrec(&rw, 'E', 1, 1))],
            &[(0, wword1(&rw, 'C')), (1, wword1(&rw, 'E'))],
            "",
            &rest,
        ),
        &root_stdin(&rw),
    );
    exit(&made, 0);
}
````

#### Edit R611: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_part1b_without_root() {
    // TRACE: RN, `@0 --root-letters B,D --held @0` (no `root`): <R> = @0,
    // letter A, no root line; the command holds `--root-letters B,D`; run
    // with KEY = A0r1, WORD1 = A1 and "…" = `--keys @1=FX1.D1r0 --role
    // alice=creator:A --role bob=heir:D --no-other-cards-on-these-paths
    // --height H --time T`: exit 0 and stdout holds AT28 (the kept
    // root-made seat @1). No line 10 (the run was given `--root-letters`).
    let rn = rn();
    let o = los_on(&[&rn], "@0 --root-letters B,D --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            s_seat_line(0, 'A', "abandon", "avocado"),
            S_LOAD_LIT.to_owned(),
            s_export(0, 'A', "m/270028'/1'/32'"),
            format!(
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --root-letters B,D --replace @0 --keys @0=KEY --word1 @0=WORD1 …`{S_CONSENT_LIT}",
                printed_value(&rn)
            ),
        ],
    );
    lacks(&out(&o), "Or, to give seats ");
    lacks(&out(&o), S_HINT_LIT);
    let pre = vec!["--keys".to_owned(), fxkey(FX_1, 'D', 1, 0)];
    let filled = s_fill(
        &s_command(&o),
        &[(0, arec(0, 1))],
        &[(0, aword1(0))],
        "",
        &s_rest(&pre, &["alice=creator:A", "bob=heir:D"], &[]),
    );
    let ran = s_run(&filled, DEVICE);
    let made = made_from(&filled, &ran);
    has_line(
        &made.stdout,
        &at28_text("letter D", &made, &format!("--card {}", printed_value(&rn))),
    );
}
````

#### Edit R612: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_room_successor() {
    // TRACE: U, `ms1@0 --held @1`: line 2; AT76 for @0 (its new letter) and
    // @1 (U's letter) at round 0; the command holds `--room 16` and
    // `--shapes <file>`, followed by the <file> clause and the consent
    // clause; run with <file> U's template as one block in card seats, KEY
    // and WORD1 from `own_seed(<L>, 0, "")` and "…" = `--keys @1=<U's
    // seat-1 seed's record at m/270028'/1'/1'>`, the roles, the sibling
    // answer and the tip: exit 0.
    let (u, up) = u();
    let ls = letters_of(&u);
    let l1 = ls[1];
    // <L>: the lowest letter U does not name (U's seat letters; U has no
    // bundle entry).
    let l = ('A'..='P')
        .find(|c| !ls.contains(c))
        .expect("a free letter");
    let o = los_on(&[&u], "ms1@0 --held @1");
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(
        b[0],
        "this card has no path convention: its successor is a full move, every seat at a new round"
    );
    assert_eq!(b[1], S_SIBLING_HINT_LIT, "line 2a after line 2");
    assert!(
        b[2].starts_with(&format!(
            "seat @0: fresh letter {l}: choose word 1 from {l}'s words ("
        )),
        "line 3: {}",
        b[2]
    );
    s_block_is(
        &o,
        &[
            b[0].clone(),
            S_SIBLING_HINT_LIT.to_owned(),
            b[2].clone(),
            S_LOAD_LIT.to_owned(),
            s_export(0, l, "m/270028'/1'/0'"),
            s_export(1, l1, "m/270028'/1'/1'"),
            format!(
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --room 16 --replace @0 --keys @0=KEY --word1 @0=WORD1 --shapes <file> …`{S_FILE_LIT}{S_CONSENT_LIT}",
                printed_value(&u)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    let new = crate::root_fixtures::own_seed(l, 0, "");
    let pre = vec![
        "--keys".to_owned(),
        format!("@1={}", record_of(&up.seed(1), "m/270028'/1'/1'", NET)),
    ];
    let rs = format!("alice=creator:{l},{l1}");
    let made = s_run(
        &s_fill(
            &s_command(&o),
            &[(0, record_of(&new, "m/270028'/1'/0'", NET))],
            &[(0, new.word1().to_owned())],
            &shapes(&[U_BLOCK]),
            &s_rest(&pre, &[&rs], &[]),
        ),
        DEVICE,
    );
    exit(&made, 0);
}
````

#### Edit R613: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_letters_short() {
    // TRACE: LX's live card with every other card of LX as `--card`,
    // `ms1@0 --held @0`: after "next:", one line, AT17; no command.
    let (x, a1, a2, a3) = full_chain();
    let o = los_on(&[&x, &a1, &a2, &a3], "ms1@0 --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &["no letter is free for seat @0: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
    lacks(&out(&o), "then run this");
}
````

#### Edit R614: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_at7_form() {
    // TRACE: N with `--card <S's strings> --card <S′'s strings>`, `ms1@0
    // --held @1`: exit 0; stderr holds AT7 prefixed "warning: "; AT47 is
    // "next:" then AT7's text, unprefixed, and nothing else.
    let n = n();
    let s1 = s_(&n);
    let s2 = s_prime(&n);
    let o = los_on(&[&n, &s1, &s2], "ms1@0 --held @1");
    exit(&o, 0);
    let at7 = format!(
        "two successors of card {}: {} and {}; a set has one live chain: give only the cards of this set's chain, and ask the creator which successor is live",
        n.digest, s1.digest, s2.digest
    );
    has_line(&err(&o), &format!("warning: {at7}"));
    s_block_is(&o, &[at7]);
}
````

#### Edit R615: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_check3_form() {
    // TRACE: N with `--card <A's strings> --card <AY's strings>`, `ms1@0
    // --held @1`: exit 0; stderr warns chain check 3; AT47 is "next:" then
    // that line, whole.
    let n = n();
    let a = a(&n);
    let ay = ay(&n);
    let o = los_on(&[&n, &a, &ay], "ms1@0 --held @1");
    exit(&o, 0);
    assert!(
        err_lines(&o).iter().any(|l| l.starts_with(&format!(
            "warning: card {}'s new seats start at @",
            ay.digest
        ))),
        "chain check 3 warned:\n{}",
        err(&o)
    );
    s_block_is(
        &o,
        &["this chain fails a chain-wide check (above): no successor can absorb it; start a new seed set, giving every card of this set as `--sibling`: see `mr procedure a-new-set-when-letters-run-out`".to_owned()],
    );
}
````

#### Edit R616: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_recipe_hot_command() {
    // TRACE: (run what you print) §7a's recipe command "`mr lost-or-stolen
    // MR1_CARD hot`" on HN, with `--held @0,@1` and the tip: exit 0, the
    // AT47 H-K form of `fj3_at47_hk_text`. The command is read from the
    // spec's §7a text (the recipe's own words), MR1_CARD = HN's strings.
    let hn = hn();
    let spec = spec_file_text();
    let line = spec
        .lines()
        .find(|l| l.contains("Run `mr lost-or-stolen MR1_CARD hot`"))
        .expect("§7a's recipe line");
    let mut w = Vec::new();
    for x in shell_words(&backticked(line, "mr lost-or-stolen ")) {
        if x == "MR1_CARD" {
            w.extend(hn.strings.iter().cloned());
        } else {
            w.push(x);
        }
    }
    assert_eq!(w.remove(0), "mr");
    w.extend(s(&["--held", "@0,@1", "--network", "testnet"]));
    w.extend(crate::root_fixtures::tip_args("testnet"));
    let o = crate::fj1_common::run(&w);
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            s_hk_line_hn(0),
            format!(
                "then run this: `mr create --supersedes {} --no-other-addenda --network testnet --replace @2 --hot-child B:24 --retire-child B/24/I …`{S_CONSENT_LIT}",
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
}
````

#### Edit R617: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_r_sources() {
    // New row (plan step S, lesson (a)): <R> is AT41's seats and AT43's,
    // each once, ascending: on N, AT41's list only (`ms1@2 --held @0`),
    // AT43's list only (`--destroyed ms1@0 --destroyed signer@0 --held
    // @1`), and both (`ms1@2 --destroyed ms1@0 --destroyed signer@0 --held
    // @1`).
    let n = n();
    let v = printed_value(&n);
    let cmd = |parts: &str| {
        format!(
            "{S_RUN_KEYS_LIT}`mr create --supersedes {v} --no-other-addenda --network testnet {parts} …`{S_CONSENT_LIT}"
        )
    };
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    assert_eq!(
        s_command_line(&o),
        cmd("--replace @2 --keys @2=KEY --word1 @2=WORD1")
    );
    let o = los_on(&[&n], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            s_seat_line(0, 'A', "abandon", "avocado"),
            S_LOAD_LIT.to_owned(),
            s_export(0, 'A', "m/270028'/1'/32'"),
            cmd("--replace @0 --keys @0=KEY --word1 @0=WORD1"),
            S_HINT_LIT.to_owned(),
        ],
    );
    let o = los_on(
        &[&n],
        "ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            s_seat_line(0, 'A', "abandon", "avocado"),
            s_seat_line(2, 'D', "copy", "divide"),
            S_LOAD_LIT.to_owned(),
            s_export(0, 'A', "m/270028'/1'/32'"),
            s_export(2, 'D', "m/270028'/1'/34'"),
            cmd(
                "--replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --keys @2=KEY --word1 @2=WORD1",
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
}
````

#### Edit R618: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_fate_triggers() {
    // New row (plan step S, lesson (a)): the parent's fate *replaced* by
    // each of its three triggers (`@<p>` in <R>, here through AT43's gone
    // seats; a seatless parent named plain by a letter item, row
    // `fj3_at47_hn_text`; a seatless parent's two carriers destroyed), and
    // *kept* (plain `hot` with a seatless parent: H-K with no
    // `--hot-parent-fp`); `--destroyed hot` alone and one destroyed carrier
    // of a seatless parent put no `@<h>` in <R> (no AT47).
    let hn = hn();
    let hs = hs();
    let o = los_on(&[&hn], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    exit(&o, 0);
    let b = s_after_next(&o);
    assert!(
        b.iter().any(|l| l.starts_with(
            "seat @2 is the hot seat and its parent B (seat @0) is replaced: the successor takes a first hot child of A, seat @0's new seed, never another child of B, "
        )),
        "H-S through the gone parent:\n{}",
        out(&o)
    );
    assert_eq!(
        s_command_line(&o),
        format!(
            "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --hot-child A:24 --first-hot-child A …`{S_CONSENT_LIT}",
            printed_value(&hn)
        )
    );
    let o = los_on(
        &[&hs],
        "--destroyed ms1@E --destroyed signer@E --held @0,@1",
    );
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(
        b[1],
        "the hot seat's new parent seed, which fills no seat: fresh letter A: choose word 1 from A's words (abandon … avocado), and dice or pills for the rest; list it in your creator role"
    );
    assert_eq!(b[2], S_LOAD_LIT, "line 5 after line 4 alone");
    assert!(
        b.iter().any(|l| l.starts_with(
            "seat @2 is the hot seat and its parent E, which fills no seat, is replaced: "
        )),
        "H-N through both carriers:\n{}",
        out(&o)
    );
    let o = los_on(&[&hs], "hot --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            "seat @2 is the hot seat: the successor takes the next hot child of E, above index 0, the stolen child's, with seed E in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes|no`; give every card of another set that holds a child of E as `--sibling`: the new child must sit above that set's children too; `--retire-child E/24/I` below names one other child of E, I its index: give it once for each other child your kit notes list on the stolen device's line and on the line of each device or backup synced with it, and leave it out when they list none".to_owned(),
            format!(
                "then run this: `mr create --supersedes {} --no-other-addenda --network testnet --replace @2 --hot-child E:24 --retire-child E/24/I …`{S_CONSENT_LIT}",
                printed_value(&hs)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    for (m, items) in [
        (&hn, "--destroyed hot --held @0,@1"),
        (&hs, "--destroyed ms1@E --held @0,@1"),
    ] {
        let o = los_on(&[m], items);
        exit(&o, 0);
        assert_eq!(
            count_line(&out(&o), "next:"),
            0,
            "{items}: no AT47:\n{}",
            out(&o)
        );
    }
}
````

#### Edit R619: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_root_line_conditions() {
    // New row (plan step S, lessons (a) and (b)): the root line's condition
    // (ii) fails (RN, `--destroyed root --destroyed signer@0 --root-letters
    // B,D --held @1`: <R> = @0 lacks root-made @1): no A skip, no root
    // line; condition (iii) fails (RN with three addenda leaving only A and
    // P free, `root --root-letters B,D --held @0`): the step takes A as
    // usual, no root line, and <chain flags> names every addendum with no
    // `--no-other-addenda`. Line 10 is silent in both (`--root-letters`).
    let rn = rn();
    let o = los_on(
        &[&rn],
        "--destroyed root --destroyed signer@0 --root-letters B,D --held @1",
    );
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            s_seat_line(0, 'A', "abandon", "avocado"),
            S_LOAD_LIT.to_owned(),
            s_export(0, 'A', "m/270028'/1'/32'"),
            format!(
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --root-letters B,D --replace @0 --keys @0=KEY --word1 @0=WORD1 …`{S_CONSENT_LIT}",
                printed_value(&rn)
            ),
        ],
    );
    let chain = s_rn_chain(&rn);
    let cards: Vec<&Made> = std::iter::once(&rn).chain(chain.iter()).collect();
    let o = los_on(&cards, "root --root-letters B,D --held @0");
    exit(&o, 0);
    let flags: Vec<String> = chain
        .iter()
        .map(|c| format!("--card {}", printed_value(c)))
        .collect();
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            s_seat_line(0, 'A', "abandon", "avocado"),
            s_seat_line(1, 'P', "useless", "zoo"),
            S_LOAD_LIT.to_owned(),
            s_export(0, 'A', "m/270028'/1'/32'"),
            s_export(1, 'P', "m/270028'/1'/33'"),
            format!(
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} {} --network testnet --root-letters B,D --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @1 --keys @1=KEY --word1 @1=WORD1 …`{S_CONSENT_LIT}",
                printed_value(&rn),
                flags.join(" ")
            ),
        ],
    );
    // Condition (ii) holding without (i): RN, `@0 @1 --root-letters B,D
    // --held @0` (every root-made seat in <R>, `root` not named): no A
    // skip, no root line.
    let o = los_on(&[&rn], "@0 @1 --root-letters B,D --held @0");
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(b[1], s_seat_line(0, 'A', "abandon", "avocado"));
    assert_eq!(b[2], s_seat_line(1, 'C', "cactus", "copper"));
    lacks(&out(&o), "Or, to give seats ");
    // All three conditions with a kept seat: RN with its first addendum
    // (new seats @2 … @5, letters C, E, F and G), `root --root-letters B,D
    // --held @0`: the A skip gives H and I, and <map> keeps each added
    // seat's letter.
    let o = los_on(&[&rn, &chain[0]], "root --root-letters B,D --held @0");
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(b[1], s_seat_line(0, 'H', "hybrid", "lend"));
    assert_eq!(
        b.last(),
        Some(&"Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters H and I, and run the same command with `--root - --root-first-card --seat-map H,I,C,E,F,G` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned()),
        "the root line:\n{}",
        out(&o)
    );
}
````

#### Edit R620: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_chain_flags() {
    // New row (plan step S, lesson (a)): <card strings> and <chain flags>
    // over the cards given: a retired positional card (HN with `--card
    // <HN1's strings>`, `ms1@1 --held @0`) prints the live base card HN1's
    // strings and `--card <HN's strings>`, AT76 at HN1's round; a live
    // addendum given (N with `--card <A's strings>`, `ms1@2 --held @0`)
    // drops `--no-other-addenda`, and the command runs (run what you
    // print).
    let hn = hn();
    let hn1 = hn1(&hn);
    let o = los_on(&[&hn, &hn1], "ms1@1 --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
            s_seat_line(1, 'A', "abandon", "avocado"),
            S_LOAD_LIT.to_owned(),
            s_export(1, 'A', "m/270028'/1'/33'"),
            format!(
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --card {} --no-other-addenda --network testnet --replace @1 --keys @1=KEY --word1 @1=WORD1 …`{S_CONSENT_LIT}",
                printed_value(&hn1),
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    let n = n();
    let a = a(&n);
    let o = los_on(&[&n, &a], "ms1@2 --held @0");
    exit(&o, 0);
    assert_eq!(
        s_command_line(&o),
        format!(
            "{S_RUN_KEYS_LIT}`mr create --supersedes {} --card {} --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …`{S_CONSENT_LIT}",
            printed_value(&n),
            printed_value(&a)
        )
    );
    let pre = vec![
        "--keys".to_owned(),
        key('B', 0, 0),
        key('C', 1, 0),
        key('G', 3, 0),
    ];
    let rs = [
        "alice=creator:B",
        "bob=heir:C",
        "carol=cosigner:A",
        "dan=cosigner:G",
    ];
    let made = s_run(
        &s_fill(
            &s_command(&o),
            &[(2, arec(2, 1))],
            &[(2, aword1(2))],
            "",
            &s_rest(&pre, &rs, &["--hot-cold-seed"]),
        ),
        DEVICE,
    );
    exit(&made, 0);
    has_line(
        &out(&made),
        "seat @2: letter A replaces F, round 1: a new seed (seed replacement)",
    );
    // A card given twice is read once (J1 plan review r2 s1-3 I-1): N with
    // `--card <N's strings>` prints no `--card`.
    let o = los_on(&[&n, &n], "ms1@2 --held @0");
    exit(&o, 0);
    assert_eq!(
        s_command_line(&o),
        format!(
            "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …`{S_CONSENT_LIT}",
            printed_value(&n)
        )
    );
    // A card given twice is read once in the sweep order too (J3 plan
    // review r1 L I-2, row 4; its AT48 half is `fj3_at48_chain_cards_order`'s,
    // step H's).
    let o = los_on(&[&n, &n], "ms1@2 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!("sweep order: shape 0 of card {}", n.digest),
    );
}
````

#### Edit R621: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_hk_runs_retire_child() {
    // New row (plan step S; FOLLOWUPS `mr-fold-j3-spec-r1-deferred-minors`
    // M-8, AT47's part): (run what you print) `fj3_at47_hk_text`'s command
    // with I = 1 (`--retire-child B/24/1`, a child the kit notes list) and
    // `fj3_at47_hk_runs`' "…": exit 0, the new child above index 1.
    let hn = hn();
    let (x0, _, _) = hot_letters();
    let x2 = letter_of(&child(&seed('B', 0), 2));
    let o = los_on(&[&hn], "hot --held @0,@1");
    exit(&o, 0);
    let w = s_swap_pair(
        &s_command(&o),
        ["--retire-child", "B/24/I"],
        &s(&["--retire-child", "B/24/1"]),
    );
    let pre = vec![
        "--seeds".to_owned(),
        words('B', 0),
        "--keys".to_owned(),
        key('B', 0, 0),
        key('D', 1, 0),
    ];
    let made = s_run(
        &s_fill(&w, &[], &[], "", &s_rest(&pre, &HN_ROLES, &[])),
        DEVICE,
    );
    exit(&made, 0);
    has_line(
        &out(&made),
        &format!(
            "seat @2 (hot): child 24/2 of B (letter {x2}) replaces child 24/0 of B (letter {x0}), round 1: a new child of the same parent"
        ),
    );
}
````

#### Edit R622: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_letters_short_new_parent() {
    // New row (plan step S, lesson (a)): AT17's <what> names "the hot
    // seat's new parent seed" when H-N's <P'> gets no letter, then "the hot
    // seat's new child" (J3 plan review r1 S I-1): HS with three addenda
    // naming every letter, `signer@E --held @0,@1`: after "next:", one line,
    // AT17; no command.
    let hs = hs();
    let chain = s_hs_chain(&hs);
    let cards: Vec<&Made> = std::iter::once(&hs).chain(chain.iter()).collect();
    let o = los_on(&cards, "signer@E --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &["no letter is free for the hot seat's new parent seed and the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
    lacks(&out(&o), "then run this");
}
````

#### Edit R623: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_addendum_form() {
    // New row (plan step S): AT47's addendum form (J3-OPEN Q6; review r1
    // I-4) measured at step S, before steps O and G print the lines rows
    // `fj3_addendum_needs_base` and `fj3_addendum_alone_gone_seat` check
    // first: AH alone, `ms1@3 --held @0`: AT47 is "next:" then the addendum
    // line, and nothing else; `mk1@2 --held @0` leaves <R> empty: no AT47.
    let hn = hn();
    let ah = ah(&hn);
    let o = los_on(&[&ah], "ms1@3 --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[format!(
            "card {} is an addendum of set {}: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command",
            ah.digest, hn.set_id
        )],
    );
    let o = los_on(&[&ah], "mk1@2 --held @0");
    exit(&o, 0);
    assert_eq!(count_line(&out(&o), "next:"), 0, "no AT47:\n{}", out(&o));
}
````

#### Edit R624: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_root_line_hot_parent() {
    // New row (plan step S, lesson (a)): the root line when `@<p>` is in
    // <list> (spec §5f *The root line*: "; the hot seat's new parent <P'> is
    // then the new root's child …") and <map>'s `hot` at `@<h>`: RH (root
    // FX1 {B, D}, hot seat @2 a child of B), `root --root-letters B,D
    // --held @1`: <R> = @0, @1 and @2, H-S with <P'> @0's new letter.
    // (run what you print) the command, then its root form.
    let rh = rh();
    let x = rh.card().seat_letters[2];
    let pool: Vec<u8> = (1..16u8).filter(|l| ![1, 3, x].contains(l)).collect();
    let c = |l: u8| mr_codec::header::letter_char(l);
    let (p, l1) = (c(pool[0]), c(pool[1]));
    let o = los_on(&[&rh], "root --root-letters B,D --held @1");
    exit(&o, 0);
    let b = s_after_next(&o);
    assert!(
        b.iter().any(|l| l.starts_with(&format!(
            "seat @2 is the hot seat and its parent B (seat @0) is replaced: the successor takes a first hot child of {p}, seat @0's new seed, never another child of B, "
        ))),
        "H-S:\n{}",
        out(&o)
    );
    let root_line = format!(
        "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {p} and {l1}, and run the same command with `--root - --root-first-card --seat-map {p},{l1},hot` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children; the hot seat's new parent {p} is then the new root's child: `create` derives it; give no seed and no records for it"
    );
    assert_eq!(
        b.last(),
        Some(&root_line),
        "the root line last:\n{}",
        out(&o)
    );
    let w = s_command(&o);
    assert!(
        s_command_line(&o).contains(&format!(
            "--replace @2 --hot-child {p}:24 --first-hot-child {p} …`"
        )),
        "H-S's part 5:\n{}",
        out(&o)
    );
    let (sp, s1) = (
        crate::root_fixtures::own_seed(p, 0, ""),
        crate::root_fixtures::own_seed(l1, 1, ""),
    );
    let rs_text = [format!("alice=creator:{p},{l1}"), format!("bob=heir:{l1}")];
    let rs: Vec<&str> = rs_text.iter().map(String::as_str).collect();
    let pre = vec!["--seeds".to_owned(), sp.words_text().to_string()];
    let made = s_run(
        &s_fill(
            &w,
            &[(0, record_at(&sp, 0, 1)), (1, record_at(&s1, 1, 1))],
            &[(0, sp.word1().to_owned()), (1, s1.word1().to_owned())],
            "",
            &s_rest(&pre, &rs, &[]),
        ),
        DEVICE,
    );
    exit(&made, 0);
    let flags = shell_words(&backticked(&root_line, "--root - "));
    let mut with = s(&["--root-letters", "B,D"]);
    with.extend(flags);
    let w2 = s_swap_pair(&w, ["--root-letters", "B,D"], &with);
    let rw = root_with_letters(&format!("{p}{l1}"));
    let made = s_run(
        &s_fill(
            &w2,
            &[(0, wrec(&rw, p, 0, 1)), (1, wrec(&rw, l1, 1, 1))],
            &[(0, wword1(&rw, p)), (1, wword1(&rw, l1))],
            "",
            &s_rest(&[], &rs, &[]),
        ),
        &root_stdin(&rw),
    );
    exit(&made, 0);
}
````

#### Edit R625: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

/// TRACE `fj3_at47_sibling_letter` (spec §5f *AT47*, Letters, "`--sibling`
/// cards included"; J3-PLAN-OPEN Q7, C+; plan step S). Mutations it kills:
/// `used` from the chain's cards alone (`.chain(run.siblings.iter())`
/// removed): letter A, and `create` refuses the printed command with AT15;
/// line 2a printed with `--sibling` given.
#[test]
fn fj3_at47_sibling_letter() {
    let n = n();
    let sb = sb(&n);
    let mut a = los_args(&[&n], "ms1@2 --held @0");
    a.extend(s(&["--sibling", &sb.value()]));
    let o = los(&a);
    exit(&o, 0);
    has_line(&out(&o), &s_seat_line(2, 'D', "copy", "divide"));
    has_line(&out(&o), &s_export(2, 'D', "m/270028'/1'/34'"));
    lacks(&out(&o), S_SIBLING_HINT_LIT);
    let pre = vec!["--keys".to_owned(), key('B', 0, 0), key('C', 1, 0)];
    let post = ["--hot-cold-seed", "--sibling", &sb.value()];
    let rest = |carol: &str| {
        let mut r = s_rest(&pre, &["alice=creator:B", "bob=heir:C", carol], &post);
        r.retain(|x| x != "--no-other-cards-on-these-paths");
        r
    };
    let made = s_run(
        &s_fill(
            &s_command(&o),
            &[(2, rec('D', 2, 1))],
            &[(2, word1('D', 2))],
            "",
            &rest("carol=cosigner:D"),
        ),
        DEVICE,
    );
    exit(&made, 0);
    has_line(
        &out(&made),
        "seat @2: letter D replaces F, round 1: a new seed (seed replacement)",
    );
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    has_line(&out(&o), &s_seat_line(2, 'A', "abandon", "avocado"));
    let refused = s_run(
        &s_fill(
            &s_command(&o),
            &[(2, arec(2, 1))],
            &[(2, aword1(2))],
            "",
            &rest("carol=cosigner:A"),
        ),
        DEVICE,
    );
    exit(&refused, 1);
    holds(
        &err(&refused),
        &format!(
            "mr: seed letter A at seat @2 is already used by card {} given to this run: ",
            sb.digest
        ),
    );
    lacks(&out(&refused), "card digest:");
}
````

#### Edit R626: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

/// TRACE `fj3_at47_sibling_hint` (spec §5f *AT47*, line 2a; J3-PLAN-OPEN
/// Q7, C+; plan step S). Mutations it kills: line 2a's condition `true`
/// (it prints with `--sibling`, and on HN `hot`, no line 3 or 4), line 2a
/// after the seat lines (or never), and, in the rows' helper,
/// `s_is_at47_line` without line 2a's start (AT47's block then ends before
/// it: `b[0]` is missing).
#[test]
fn fj3_at47_sibling_hint() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(
        b.first(),
        Some(&S_SIBLING_HINT_LIT.to_owned()),
        "line 2a right after \"next:\":\n{}",
        out(&o)
    );
    assert!(
        b.get(1).is_some_and(|l| l.starts_with("seat @2: ")),
        "the seat line right after line 2a:\n{}",
        out(&o)
    );
    let mut a = los_args(&[&n], "ms1@2 --held @0");
    a.extend(s(&["--sibling", &n.value()]));
    let o = los(&a);
    exit(&o, 0);
    has_line(&out(&o), &s_seat_line(2, 'A', "abandon", "avocado"));
    lacks(&out(&o), S_SIBLING_HINT_LIT);
    let hn = hn();
    let o = los_on(&[&hn], "hot --held none");
    exit(&o, 0);
    has_line(&out(&o), "next:");
    lacks(&out(&o), S_SIBLING_HINT_LIT);
}
````

#### Edit R627: `crates/mr-cli/tests/fj3_at47.rs` (append)

````rust

#[test]
fn fj3_at47_letters_short_hot_child() {
    // New row (J3 plan review r1 S I-1): with `@<h>` in <R>, the successor's
    // new hot child needs a free letter too: HS with three addenda naming
    // every letter, `hot --held @0,@1` (H-K, no seat but `@<h>` to fill):
    // after "next:", one line, AT17 for "the hot seat's new child"; no
    // command.
    let hs = hs();
    let chain = s_hs_chain(&hs);
    let cards: Vec<&Made> = std::iter::once(&hs).chain(chain.iter()).collect();
    let o = los_on(&cards, "hot --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &["no letter is free for the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
    lacks(&out(&o), "then run this");
}
````

#### Edit E601: `design/TRACE_mr_v0_1.md` (replace)

````
stdin `root_with_letters("C,E")`'s words: exit 0 | P | FJ3 | fj3_at47_root_line_runs | |
````

````
stdin `root_with_letters("CE")`'s words (the helper takes the letters without commas): exit 0 | P | FJ3 | fj3_at47_root_line_runs | |
````

#### Edit E602: `design/TRACE_mr_v0_1.md` (replace)

````
  `fj2_common::root_with_letters("C,E")` on testnet, with `R.C0r1`,
````

````
  `fj2_common::root_with_letters("CE")` on testnet, with `R.C0r1`,
````
