# W-14 stage 1 spec: the measurement behind spec §11.1's and TRACE's lists
# of the tests stage 1 changes. It patches a checkout of `0e99b034` (the
# stage 1 spec's code base) with one of three probes; the whole suite run on
# the patched copy names every test that pins what the probe changes.
#
# Usage, from the root of a scratch worktree at 0e99b034 (never under /tmp):
#   python3 -I <this repo>/design/w14-tools/stage1probe.py a   # walk 2b alone
#   python3 -I <this repo>/design/w14-tools/stage1probe.py b   # the horizon's high bit alone
#   python3 -I <this repo>/design/w14-tools/stage1probe.py c   # every stage-1 text marked
#   CARGO_TARGET_DIR=<off /tmp> cargo nextest run --locked --workspace --no-fail-fast > run.log
#   grep -E '^\s+FAIL \[' run.log | sed -E 's/.*\) //; s/^mr-[a-z]*::[a-z_]* //' | sort -u
# Measured 2026-10-27 (4,229 tests run each): a fails 21, b 7, c 74; with
# `fj3_proc_page_kept_as_lost`, which the stage-1 text alone fails (Fable
# final M1), 99 distinct, 96 of them TRACE rows.
# Probe a also applies, unchanged, at 4fc748a6, 77f65997 and 9f1fdba0: spec
# §11.1 re-captures the fold J guards' bases there (then stage1rebase.py).
#
# What it does not cover: (a) changes only the derivation's loop (each letter
# restarts at the base), not the API (`grown`, the T3g text); (b) only the
# header's write and read and `create`'s range check; (c) marks each stage-1
# text where the code prints it ("PROBE"), adds G31's line on every
# later-card run, the later-card line on a later card given
# `--root-letters`, the `--grown` flag and the `[N:]L,…` value name, but
# builds none of the per-root logic: a test that would only change once the
# per-root forms or refusals are built is not in its list (the stage's new
# rows cover those). (c) marks only phrases the frozen code text holds; a
# page whose frozen text had no such phrase (`a-lost-item-kept-as-lost`) is
# found by running the suite at the spec's head. A test failing for a
# probe's own artefact would be listed too; none was seen (each failure was
# read against its probe).
import re, sys


def sub(path, old, new, count=1):
    s = open(path, encoding='utf-8').read()
    n = s.count(old)
    if n != count:
        sys.exit('%s: %r found %d times, want %d' % (path, old[:60], n, count))
    open(path, 'w', encoding='utf-8').write(s.replace(old, new))


def probe_a():
    p = 'crates/mr-codec/src/bip85.rs'
    s = open(p, encoding='utf-8').read()
    old = """    let mut out = Vec::new();
    let mut i = base;
    for l in 1..=15u8 {
        if mask & (1 << (15 - l)) == 0 {
            continue;
        }
        loop {"""
    new = """    let mut out = Vec::new();
    for l in 1..=15u8 {
        if mask & (1 << (15 - l)) == 0 {
            continue;
        }
        // W-14 stage 1 probe: walk 2b, every letter's search starts at BASE.
        let mut i = base;
        loop {"""
    assert s.count(old) == 1
    open(p, 'w', encoding='utf-8').write(s.replace(old, new))


def probe_b():
    p = 'crates/mr-codec/src/header.rs'
    s = open(p, encoding='utf-8').read()
    old_w = """            if y >= 1 << HORIZON_BITS {
                return bad(format!("horizon {y} does not fit {HORIZON_BITS} bits"));
            }
            w.write_bits(u64::from(y), HORIZON_BITS);
            w.write_bits(0, 1); // the reserved floor flag"""
    new_w = """            if y > 63 {
                return bad(format!("horizon {y} does not fit 6 bits"));
            }
            w.write_bits(u64::from(y & 31), HORIZON_BITS);
            w.write_bits(u64::from(y >> 5), 1); // the horizon's high bit, where the floor flag was"""
    old_r = """        let y = read(r, HORIZON_BITS, "horizon")? as u8;
        if y < HORIZON_MIN {
            return Err(Error::HorizonTooSmall(y));
        }
        if read_bit(r, "floor flag")? {
            return Err(Error::ReservedFlag("floor"));
        }
        Some(y)"""
    new_r = """        let low = read(r, HORIZON_BITS, "horizon")? as u8;
        let y = low + if read_bit(r, "horizon high bit")? { 32 } else { 0 };
        if y < HORIZON_MIN {
            return Err(Error::HorizonTooSmall(y));
        }
        Some(y)"""
    assert s.count(old_w) == 1 and s.count(old_r) == 1
    open(p, 'w', encoding='utf-8').write(s.replace(old_w, new_w).replace(old_r, new_r))
    p = 'crates/mr-codec/src/app/create.rs'
    s = open(p, encoding='utf-8').read()
    assert s.count("            Some(y) if y > 31 => {") == 1
    s = s.replace("            Some(y) if y > 31 => {", "            Some(y) if y > 63 => {")
    s = s.replace("the horizon field holds 11 … 31 years (§3)", "the horizon field holds 11 … 63 years (§3)")
    open(p, 'w', encoding='utf-8').write(s)


def probe_c():
    E = 'crates/mr-codec/src/error.rs'
    C = 'crates/mr-codec/src/chain_text.rs'
    L = 'crates/mr-codec/src/lost_text.rs'
    P = 'crates/mr-codec/src/fold_j_pages.in'
    R = 'crates/mr-codec/src/root_procedures.in'
    # printed checks
    sub(E, "`mr child --network {network}`, root {root} typed", "`mr child --network {network} --letters {letter}`, root {root} typed")
    sub(E, "run `mr child --check --network {net} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat",
           "run `mr child --check --network {net} --letters PROBE MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat")
    sub(E, "rehearse yearly, on the offline computer: `mr child --check --network {net} MR1_CARD`", "rehearse yearly, on the offline computer: `mr child --check --network {net} --letters PROBE MR1_CARD`")
    sub(E, "; give `create` `--root-letters {letters}` on every later card of this set\"",
           "; this set has 1 root: give `create` on every later card of this set these flags, as printed: `--root-letters {letters} --grown none`, and `mr lost-or-stolen` on this set the same flags\"")
    sub(E, "so a written horizon is 11 to 31", "so a written horizon is 11 to 63")
    # §5e texts
    sub(C, "Copy the letters again from every line \\\"root … made letters …\\\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if {l} is not in those lines, give their letters exactly", "Copy the values again: PROBE. If {l} is not in that line, give its values exactly")
    sub(C, "If any line \\\"root … made letters …\\\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in {list}, stop and run `create` again with every letter of those lines", "If the line PROBE names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed")
    sub(C, "before you engrave this card or deposit anything: with each root plate of this set that made {} out in turn (the lines \\\"root … made letters …\\\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network {network} {} {}` once per such plate, typing that plate at its prompt; each run must pass.",
           "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network {network} --letters {} {} {}`; each run must pass.")
    sub(C, "rehearse yearly, on the offline computer: `mr child --check --network {network} MR1_CARD`, typing in turn each root plate of this set that made {} (the lines \\\"root … made letters …\\\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \\\"letter <L>: replaced on this card\\\".",
           "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): with root 1's plate, `mr child --check --network {network} --letters {} MR1_CARD`; each run must exit 0 (it prints no words).")
    sub(C, "The letters your set's roots made, as every line", "The letters your set's roots made, PROBE every line")
    sub(C, "the letters your old roots made (every line", "the letters your old roots made (PROBE every line")
    sub(C, "pub const ROOT_LETTERS_VALUE: &str = \"give root letters B to P, comma-separated\";", "pub const ROOT_LETTERS_VALUE: &str = \"give root letters B to P, comma-separated; with two or more roots, one `--root-letters <n>:<letters>` per root, <n> from 1\";")
    s = open(C, encoding='utf-8').read()
    i = s.index('"{open}a room successor (a full move) that replaces every seat root 1 made')
    j = s.index('every line', i)
    open(C, 'w', encoding='utf-8').write(s[:j] + 'PROBE line' + s[j + len('every line'):])
    s = open(C, encoding='utf-8').read()
    i = s.index('"Or, to give seats {list} a new root\'s children')
    j = s.index('added after `--root-letters', i)
    open(C, 'w', encoding='utf-8').write(s[:j] + 'added after PROBE `--root-letters' + s[j + len('added after `--root-letters'):])
    # §5f texts
    for old in ["copy the letters from every line", "copy the letters again from every line",
                "adding `--root-letters` with the letters from every line", "add `--root-letters` with the letters from every line"]:
        sub(L, old, old.replace('every line', 'PROBE line'))
    # pages
    s = open(P, encoding='utf-8').read()
    n = s.count('with the letters from every')
    s = s.replace('with the letters from every', 'with the letters from PROBE every')
    s = s.replace('LETTERS from\nevery line', 'LETTERS from\nPROBE every line')
    s = s.replace('"root made letters LIST"', '"PROBE root made letters LIST"')
    open(P, 'w', encoding='utf-8').write(s)
    print('pages: %d "with the letters from every" marked' % n)
    s = open(R, encoding='utf-8').read()
    for old, new in [("`mr child --network NET`, the root's", "`mr child --network NET --letters LETTERS`, the root's"),
                     ("`mr child --check --network NET MR1_CARD`", "`mr child --check --network NET --letters LETTERS MR1_CARD`"),
                     ("`mr child --network NET`, load its words", "`mr child --network NET --letters LETTERS`, load its words"),
                     ("give `create` `--root-letters` with your root letters on each", "give `create` on each PROBE"),
                     ("(the chain still walks the whole mask)", "(PROBE)")]:
        c = s.count(old)
        print('root_procedures.in: %r x%d' % (old[:40], c))
        s = s.replace(old, new)
    open(R, 'w', encoding='utf-8').write(s)
    # CLI: value names and --grown
    sub('crates/mr-cli/src/create.rs', 'value_name = "L,…", requires = "later_card"', 'value_name = "[N:]L,…", requires = "later_card"')
    sub('crates/mr-cli/src/lost_or_stolen.rs', 'value_name = "L,…", value_parser', 'value_name = "[N:]L,…", value_parser')
    sub('crates/mr-cli/src/create.rs', '    pub root_letters: Option<std::collections::BTreeSet<u8>>,\n',
        '    pub root_letters: Option<std::collections::BTreeSet<u8>>,\n    /// The seeds of this set grown from another seat\'s seed, as the line "later cards …" in the kit notes of this set\'s newest card prints them: `none`.\n    #[arg(long, value_name = "none", requires = "later_card")]\n    pub grown: Option<String>,\n')
    sub('crates/mr-cli/src/create.rs', '            root_letters,\n            epochs,', '            root_letters,\n            grown,\n            epochs,')
    sub('crates/mr-cli/src/create.rs', '            root_letters: take(root_letters),\n', '            root_letters: take(root_letters),\n            grown: take(grown),\n')
    sub('crates/mr-codec/src/app/request.rs', '    pub root_letters: Option<std::collections::BTreeSet<u8>>,\n', '    pub root_letters: Option<std::collections::BTreeSet<u8>>,\n    /// `--grown none` (W-14 stage 1 probe).\n    pub grown: Option<String>,\n')
    s = open('crates/mr-codec/src/app/request.rs', encoding='utf-8').read()
    i = s.index('root_first_card: Default::default(),')
    s = s[:i] + 'grown: Default::default(),\n            ' + s[i:]
    open('crates/mr-codec/src/app/request.rs', 'w', encoding='utf-8').write(s)
    sub('crates/mr-cli/src/lost_or_stolen.rs', '    pub root_letters: Option<BTreeSet<u8>>,\n    /// A card of another set',
        '    pub root_letters: Option<BTreeSet<u8>>,\n    /// The seeds of this set grown from another seat\'s seed, as the line "later cards …" in the kit notes of this set\'s newest card prints them: `none`.\n    #[arg(long, value_name = "none")]\n    pub grown: Option<String>,\n    /// A card of another set')
    # G31 and the later-card line on later cards
    sub('crates/mr-codec/src/app/create/chainrun.rs', '    if flag == "--supersedes" {\n        return successor(',
        '    r.line("root values given: PROBE G31".to_owned());\n    if flag == "--supersedes" {\n        return successor(')
    sub('crates/mr-codec/src/kits.rs', '    pub successor_rehearsal: Vec<u8>,\n}', '    pub successor_rehearsal: Vec<u8>,\n    /// probe: a later card given `--root-letters` and no root.\n    pub probe_later_line: bool,\n}')
    sub('crates/mr-codec/src/kits.rs', '            successor_rehearsal: Vec::new(),', '            successor_rehearsal: Vec::new(),\n            probe_later_line: false,')
    sub('crates/mr-codec/src/kits.rs', '    if r.role == Role::Creator && !card.successor_rehearsal.is_empty() {',
        '    if r.role == Role::Creator && card.probe_later_line {\n        notes.push("later cards are PROBE".to_owned());\n    }\n    if r.role == Role::Creator && !card.successor_rehearsal.is_empty() {')
    sub('crates/mr-codec/src/app/create.rs', '        kc.successor_rehearsal = chainrun::rehearsal_letters(a, ch, &c, root_mode);',
        '        kc.successor_rehearsal = chainrun::rehearsal_letters(a, ch, &c, root_mode);\n        kc.probe_later_line = a.root_letters.is_some() && a.root.is_empty();')

    # the root procedure pages' other two wrapped sites, and `upgrade`'s
    # CreateArgs (its twin has no `--grown`)
    s = open(R, encoding='utf-8').read()
    s = s.replace("--check --network NET MR1_CARD` with it: it prints", "--check --network NET --letters LETTERS MR1_CARD` with it: it prints", 1)
    s = s.replace("`mr child --check\n   --network NET MR1_CARD`, typing root N's plate", "`mr child --check\n   --network NET --letters LETTERS MR1_CARD`, typing root N's plate", 1)
    open(R, 'w', encoding='utf-8').write(s)
    sub('crates/mr-cli/src/upgrade.rs', '            root_letters: None,', '            root_letters: None,\n            grown: None,')


if __name__ == '__main__':
    which = sys.argv[1] if len(sys.argv) > 1 else ''
    {'a': probe_a, 'b': probe_b, 'c': probe_c}.get(which, lambda: sys.exit('usage: stage1probe.py a|b|c'))()
    print('probe %s applied' % which)
