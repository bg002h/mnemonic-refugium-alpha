#!/usr/bin/env python3
"""Spec gate for design/SPEC_refugium_mr1.md section 18 (pp-mr-read-verbs).

Stages (each prints PASS/FAIL lines; the run exits 0 iff every check passes):
  cites   every `<name>.rs:N[-M]@725d131d8` in section 18 names a file under
          crates/ that has at least M (or N) lines at that commit, and, for
          the cites CODE_ANCHORS pins, holds its anchor text in those lines;
          every `45-mr.md@<rev>:L<n>[-<m>]` / bare `L<n>[-<m>]` cite and the
          `46-mr-sitting.md@<rev>:L<n>` cite in section 18 holds, at toolkit
          <rev>, the anchor text this script pins for it (TOOLKIT, default
          /scratch/code/shibboleth/mnemonic-toolkit); every
          `SPEC_refugium_mr1.md:L<n>-<m>` cite holds its pinned anchor in
          SPEC (the file gated), and `SPEC_w1t_mr_sitting_tui.md:<n>` at
          725d131d8;
  quotes  every old text section 18 says changes is in the code at
          725d131d8 (git show, fixed-string match);
  tests   design/pp-mr-read-verbs-tests.tsv: 132 distinct tests, each fn
          defined in the file it names at 725d131d8, each cause a known one;
  red     every row between <!-- gate:red --> and its end runs against MR (an
          `mr` built from 725d131d8; default: `mr` on PATH): its Today
          checks all hold and its Expected checks do not all hold (the row
          is RED); fixtures: the seven cards CARD_FP, CARD_NOFP, CARD_ZERO,
          CARD_MIX, CARD_PA, CARD_AZ, CARD_AA made with `create` from the
          spec's arguments, the F_* files, the stdin tokens {A} {Z} {L}
          {AB}; checks rc=, err~, err!~, err1~, out~, out!~ and outw~/outw!~
          (stdout with every run of white space made one space);
  all     cites, quotes, tests, red, in that order.
`--self-test` plants, each into a scratch copy, a cite past its file's end,
a changed old text, a renamed TSV test and a changed Today text, and requires
cites, quotes, tests and red to FAIL on them; it exits 0 iff all four fail.
No stage, or an unknown one: exit 2.

What it does NOT cover: the build (no row's Expected is seen to PASS: there
is no planted build); the terminal row pp_rv_stdin_terminal_label (needs a
pseudo-terminal), item 11's parentage rows and the other harness and build
rows the spec places in named test files (need a record-minted card, a kit,
a hot card or an in-process request); that the TSV is complete (the build's full suite is the authority,
section 18); that item 10's new texts read well or cover every printed
place (only the old texts' presence is checked); the manual's new wording
and the WORDING_REVIEW row; TRACE; CI.
"""
import os, re, subprocess, sys, tempfile

ROOT = subprocess.run(['git', '-C', os.path.dirname(os.path.abspath(__file__)), 'rev-parse',
                       '--show-toplevel'], capture_output=True, text=True, check=True).stdout.strip()
BASE = '725d131d8'
SPEC = os.environ.get('SPEC', os.path.join(ROOT, 'design/SPEC_refugium_mr1.md'))
TSV = os.environ.get('TSV', os.path.join(ROOT, 'design/pp-mr-read-verbs-tests.tsv'))
TOOLKIT = os.environ.get('TOOLKIT', '/scratch/code/shibboleth/mnemonic-toolkit')
MR = os.environ.get('MR') or subprocess.run(['sh', '-c', 'command -v mr'], capture_output=True,
                                             text=True).stdout.strip() or 'mr'
TSV_COUNT = 132
CAUSES = ('export', 'text', 'text-snapshot', 'corpus', 'kit-text', 'kit-golden', 'kit-base')
SEED_A = ' '.join(['abandon'] * 23 + ['art'])
SEED_Z = ' '.join(['zoo'] * 23 + ['vote'])
SEED_L = 'legal winner thank year wave sausage worth useful legal winner thank yellow'
PLATE_K0 = 'mk1qpvlprpqqsqs464za2yte2ftlcpue0vssqygrqyqsqygpqyqsqyqgdv8e7plwsak59tq4kasmsq3cvfsvv972e3ynydysth38vyfpwahmtmg mk1qpvlprppp59ddq4y3hqzq42v0kqwyqczp69skq6k9jcrs6p803mdwnulgexwqxl7nsk5sczjmks4adt22z4k0s3n4ycral9qc5q4tts5v'
SC_MIX0 = '863df86a0e5b3309:@0=sc:1ef6-1c98-8ddc-fc67-58a6-0266-d894-7c0c'
K0 = "[88bca92b/270028'/1'/0']tpubDCzf4LxDMRUmHV8m4wMcpQH5mTK2qR6RabQgAY3GG58FGq71xSHSZYGdkQSt8W2qPSL9mP8vNFy5qU46yn4Pk85SyQ4xrvxykjXyaKt93uA"
RED_ROWS = 68
# Seat @0's seat-key line of CARD_FP (spec section 18, the gate fixtures).
SL_A = ("seat key: seat @0 (letter A): origin path m/" + K0.split(']')[0].split('/', 1)[1]
        + ", xpub " + K0.split(']')[1] + ", fingerprint 88bca92b")
K1 = "[244c267a/270028'/1'/1']tpubDDo2Qo3oiq4c4o55wJyvQVSRf6gbKVwQbF36z1YzaahCkAi1hdamcThM9fRKAs6J2cz9fvfEgjpNBh6f6HwEQHSgV3wNaTrca4DHFCbS4ZL"
# Seed Z with passphrase "x" at seat path 0, and seed A with TREZOR at seat path 1 (spec section 18,
# CARD_PA, CARD_AZ, CARD_AA).
KZX0 = "[d7bd39df/270028'/1'/0']tpubDDeLih4sJ1bU9837vCjdnF97wDc2tDNeYnthnRWkPQRvP5LPWyx1hXGumbsSn9C6Z6mXyu3YGyFNuzj54Q2rzDj2X3DE9hfRDnwDq6KcN2i"
KA1 = "[88bca92b/270028'/1'/1']tpubDCzf4LxDMRUmK8vtgAaYyHTJwsrrsRxaPiS89YacyktH4Rj2cA3dvxPAKNSMjndRRxaQtQtgKWbmfff7ETBC4KscTVhjApck9ezkrfFHchM"
SEED_AB = ' '.join(['abandon'] * 11 + ['about'])

# Manual cites: (first line, last line) -> a text that must be in that range.
MANUAL_ANCHORS = {
    (129, 129): '`verify`, `member` and `address` refuse (exit 1):',
    (131, 138): 'no passphrase yet: if seed <n> has one, leave it out, and plate <k>',
    (139, 144): 'take no passphrase yet: if seed <n> has one, leave it out and give its',
    (145, 159): 'take no passphrase yet: if seed <n> has one, leave it out and give seat',
    (160, 176): "passphrase yet: if seed <n> has one, leave it out and give the hot",
    (234, 235): '(`mr` takes none here)',
    (322, 324): '(`export`\n  takes no passphrase: leave such a seed out)',
    (332, 332): "Where the seat's seed has a passphrase the read verbs cannot take",
    (344, 354): 'On a card with fingerprints, `export` still tries a seed',
    (356, 364): '`verify`, `member`, `address` and `export` take no BIP-39 passphrase yet',
    (1829, 1829): '(`verify` takes no passphrase: if your seed has one',
    (5025, 5026): "which `export` takes none for",
    (2017, 2025): '| `--accept-seed-language <n>` |',
    (2332, 2349): '| `--accept-seed-language <n>` |',
    (2512, 2528): '| `--accept-seed-language <n>` |',
    (5006, 5020): '| `--seat-check <[SET_ID:]@I=sc:HEX>` |',
    (1991, 1991): 'form takes no passphrase yet.',
    (6934, 6934): 'no address is printed for this card yet.',
    (6938, 6938): 'to sign for shape <k> with the signer holding seat @<i>',
    # Fold of Brian's 2026-11-24 rulings (items 7 (g), 10, 11).
    (1878, 1889): "`--passphrase` is refused here (exit 2): ``` `verify` takes no",
    (2025, 2025): "| `--passphrase <n>=<->` | Refused (exit 2): seed L's passphrase is asked on stdin",
    (5267, 5267): 'without its passphrase (`export` takes none) derives another child',
    (6941, 6941): 'The hot-seat parts (`"HOT_RECORD"` and its clause;',
    (7762, 7762): 'that has no passphrase of its own: its ms1 plate or its words',
    (7841, 7841): 'that has no passphrase of its own: its ms1 plate or its words',
    (3191, 3200): "checklist adds a records-only step, since `mr verify`'s card form takes",
    (4050, 4053): 'bag, each with its flag, as the sheet prints it (a seed with a passphrase cannot',
    (4056, 4064): "`export` cannot find that seat's funds until `mr` takes passphrases",
    (4103, 4107): 'out of `--seeds`, since that kit\'s plates fill its seats; when every',
    (881, 885): "seed with its own passphrase is given by its seat's record in `--keys`.",
    (920, 923): 'has one, leave it out" is only for a seed that really has its own',
    (953, 955): 'line it is then left out of `--seeds`, and its record in `--keys`',
}
# The mr-sitting chapter's cites: (first line, last line) -> anchor.
SITTING_ANCHORS = {
    (615, 615): "mr verify's wallet card check takes no passphrase",
}
# Spec self-cites `SPEC_refugium_mr1.md:L<n>-<m>` -> anchor (in SPEC, the
# file gated; section 18 is the file's last section, so these lines do not
# move with it).
SPEC_ANCHORS = {
    (16436, 16448): 'cannot fill its seats in `export` yet',
    (16466, 16471): "read verbs take no passphrase until the build's",
    (16621, 16625): 'seats in `export` yet, as `mr` takes no passphrase',
    (16672, 16688): 'until `mr` takes passphrases, FOLLOWUPS',
    (16725, 16729): 'holder of a seed with a passphrase leaves it out',
    (20363, 20370): 'is given by its seat\'s record in `--keys`.',
    (20399, 20402): 'is only for a seed that really has its own',
    (20432, 20434): 'line it is then left out of `--seeds`, and its record in `--keys`',
    (22091, 22122): 'takes no passphrase yet): leave it out of',
    (22184, 22207): 'given here (`mr member` takes no passphrase yet)',
    (26462, 26466): "(a seed with its own passphrase is given by its seat's",
    (26539, 26561): 'cannot take yet: leave seed',
    (28259, 28263): '(a seed with its own passphrase is given by its seat\'s record',
}
# Code cites whose content is pinned too: (file name, first, last) -> anchor
# (in the file of that name at BASE; the longest such file when two share it).
CODE_ANCHORS = {
    ('guard.rs', 3257, 3259): 'own, one seed per line (a seed with its own passphrase is given by its',
    ('guard.rs', 3417, 3460): "has a passphrase, which `mr verify`'s card form cannot take yet",
    ('error.rs', 808, 808): 'every other seed your role lists that has no passphrase of its own: its ms1 plate',
    ('error.rs', 1096, 1097): 'SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own',
    ('kits.rs', 3111, 3111): 'for a seed with a passphrase, leave it out and compare the xpub',
    ('kits.rs', 3344, 3344): 'since that kit\'s plates fill its seats',
    ('kits.rs', 4372, 4378): "until `mr` takes passphrases",
    ('chain_text.rs', 225, 225): '(`mr address` takes no passphrase yet): leave it out of KIT_SEEDS',
    ('chain_text.rs', 261, 261): '(`mr member` takes no passphrase yet): leave it out of KIT_SEEDS',
    ('session.rs', 1897, 1897): "mr verify's wallet card check takes no passphrase",
    ('verify.rs', 169, 169): "`verify` takes no `--passphrase`: it asks for the hot child's parent's passphrase",
    ('verify.rs', 65, 66): "Refused (exit 2): seed L's passphrase is asked on stdin when",
    ('parentage.rs', 110, 116): '"`--passphrase` names seed {n}, not seed {lc}',
    ('parentage.rs', 197, 335): 'fills no seat, so nothing on the card checks its passphrase: type it again:',
    ('parentage.rs', 321, 332): 'fills no seat, so nothing on the card checks its passphrase: type it again:',
    ('hotrun.rs', 1403, 1403): 'a seed with its own passphrase given by its seat\'s plate or record',
}

# Old code texts section 18 replaces: (file at BASE, fixed string).
OLD_TEXTS = [
    ('crates/mr-codec/src/error.rs', '" (`verify`, `member` and `address` take no passphrase yet: if seed {seed} has one, leave it out{tail})"'),
    ('crates/mr-codec/src/error.rs', 'no_passphrase_note(*.seed, " and give the hot child\'s own words in its place")'),
    ('crates/mr-codec/src/error.rs', 'no_passphrase_note(seed, " and give its seat\'s mk1 plate with `--keys`")'),
    ('crates/mr-codec/src/error.rs', 'no_passphrase_note(seed, &format!(", and {kind} {plate} fills the seat"))'),
    ('crates/mr-codec/src/error.rs', 'const SEAT_LINE_NO_PASSPHRASE: &str = "`verify` takes no passphrase: if your seed has one, compare the xpub your signer shows at the line\'s origin path with the line";'),
    ('crates/mr-codec/src/error.rs', "or its parent seed, if it has no passphrase (`mr` takes none here), with `--seeds`"),
    ('crates/mr-codec/src/seating.rs', 'if self.verb != SeatVerb::Export {\n                return Err(self.no_fingerprint_seed(seats[0], l)?);'),
    ('crates/mr-codec/src/seating.rs', 'seed {} is tried'),
    ('crates/mr-codec/src/seating.rs', '"; seed {n} signs nothing here: a wrong seed or a wrong passphrase? (`export` takes no passphrase: leave such a seed out)"'),
    ('crates/mr-codec/src/export.rs', "`member` and `export` take no passphrase: leave such a seed out and give its seat's mk1 plate with `--keys`"),
    ('crates/mr-codec/src/export.rs', "`member` and `export` take no passphrase: leave such a seed out: its seat's mk1 plate, on this line or given with `--keys`, stands for it"),
    ('crates/mr-codec/src/app/export.rs', '(a wrong seed, or one with a passphrase, which `export` takes none for)'),
    ('crates/mr-codec/src/app/export.rs', '(`export` takes no passphrase, so a seed that has one does not derive it)'),
    ('crates/mr-cli/src/common.rs', "note: `member`, `address`, `export` and `verify`'s card form take no passphrase; `create` and `upgrade` do"),
    ('crates/mr-cli/src/common.rs', "note: `verify`'s card form takes no passphrase; its parentage form (`--hot-record`) takes the hot child's parent's"),
    ('crates/mr-codec/src/error.rs', '"{} {seats} {} unconfirmed: nothing on this card checks {}; give {} or device \\\n         records, or your kit notes\' `--seat-check` values, or pass `--accept-unconfirmed-seeds`"'),
    ('crates/mr-codec/src/seating.rs', '"a wrong seed or passphrase gives descriptors that find nothing"'),
    # Fold of Brian's 2026-11-24 rulings: items 7 (g), 10 and 11.
    ('crates/mr-cli/src/verify.rs', '"`verify` takes no `--passphrase`: it asks for the hot child\'s parent\'s passphrase on stdin, twice, when `--hot-parent-passphrase yes` is given; a passphrase is never typed on the command line"'),
    ('crates/mr-cli/src/verify.rs', "/// Refused (exit 2): seed L's passphrase is asked on stdin when\n    /// `--hot-parent-passphrase yes`"),
    ('crates/mr-codec/src/guard.rs', "own, one seed per line (a seed with its own passphrase is given by its \\\n                 seat's record or plate in `--keys`), and"),
    ('crates/mr-codec/src/guard.rs', '"seed {} (letter {}) has a passphrase, which `mr verify`\'s card form cannot take yet"'),
    ('crates/mr-codec/src/error.rs', "SEEDS_YOU_HOLD every word set `mr child` printed for this card, and every other seed your role lists that has no passphrase of its own: its ms1 plate or its words, one seed per line, and KEY_1, KEY_2 and so on those fresh records and plates, one quoted value each (a seed with its own passphrase is given by its seat's record in `--keys`):"),
    ('crates/mr-codec/src/error.rs', '"SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own",'),
    ('crates/mr-codec/src/kits.rs', "; for a seed with a passphrase, leave it out and compare the xpub your signer shows at each line's origin path with that line"),
    ('crates/mr-codec/src/kits.rs', "(a seed with a passphrase cannot fill its seats in `export` yet, as `mr` takes no passphrase: leave it out of `--seeds`, since that kit's plates fill its seats; when every seed you hold has one, give no `--seeds`: the plates still find this set's funds, and you spend them with your signer)"),
    ('crates/mr-codec/src/kits.rs', "(a seed with a passphrase cannot fill its seats in `export` yet, as `mr` takes no passphrase: leave it out of `--seeds`, and drop `--seeds` when every seed you hold has one{tail})"),
    ('crates/mr-codec/src/kits.rs', "; without it `export` cannot find that seat's funds until `mr` takes passphrases"),
    ('crates/mr-codec/src/chain_text.rs', " (this kit holds no seed, or only seeds with a passphrase, below)"),
    ('crates/mr-codec/src/chain_text.rs', "; a seed with a passphrase cannot be given here (`mr address` takes no passphrase yet): leave it out of KIT_SEEDS;"),
    ('crates/mr-codec/src/chain_text.rs', "keep it as before, for the next `mr address`, `mr verify` and `mr member` run, where H and T are"),
    ('crates/mr-codec/src/chain_text.rs', "; a seed with a passphrase cannot be given here (`mr member` takes no passphrase yet): leave it out of KIT_SEEDS and"),
    ('crates/mr-codec/src/chain_text.rs', "so that seat's own signer cannot register this policy until `mr` takes passphrases"),
    ('crates/mr-codec/src/root_procedures.in', "and every other seed your role lists that has no passphrase of\nits own (a seed of yours no root made: its ms1 plate, or its words); a\nseed with its own passphrase is given by its seat's record in `--keys`."),
    ('crates/mr-codec/src/root_procedures.in', "**Never leave\n  the seed out of `--seeds` to make the line pass**: `mr`'s \"if seed N\n  has one, leave it out\" is only for a seed that really has its own\n  passphrase."),
    ('crates/mr-codec/src/root_procedures.in', "line it is then left out of `--seeds`, and its record in `--keys`\n    fills its seat."),
    ('crates/mr-sitting/src/session.rs', "; a seed with a passphrase is checked as that list says for it (mr verify's wallet card check takes no passphrase: its holder loads the seed with its passphrase on their Coldcard, checks the fingerprint on the Coldcard's main screen, then, from mr-gui, registers this Refugium wallet on the Coldcard with its Skip Checks setting off), never by typing the seed without its passphrase"),
    ('crates/mr-codec/src/app/verify/parentage.rs', '"`--passphrase` names seed {n}, not seed {lc}: the parentage form takes seed {lc}\'s passphrase only; give a seed that has a passphrase by its seat\'s plate or record in `--keys`, not in `--seeds`"'),
    ('crates/mr-codec/src/app/verify/parentage.rs', '"seed {lc}, the hot child\'s parent, fills no seat, so nothing on the card checks its passphrase: type it again:"'),
    ('design/SPEC_w1t_mr_sitting_tui.md', "mr verify's wallet card check takes no passphrase: its holder loads the seed with its passphrase on their Coldcard"),
]

results = []


def check(name, ok, detail=''):
    results.append(ok)
    print(f"{'PASS' if ok else 'FAIL'} {name}{(': ' + detail) if detail and not ok else ''}")


def section18(spec_path):
    s = open(spec_path, encoding='utf-8').read()
    i = s.find('\n## 18. ')
    if i < 0:
        return ''
    j = s.find('\n## 19. ', i + 1)
    return s[i:] if j < 0 else s[i:j]


def git_show(rev, path, repo=ROOT):
    r = subprocess.run(['git', '-C', repo, 'show', f'{rev}:{path}'], capture_output=True)
    return r.stdout.decode('utf-8', 'replace') if r.returncode == 0 else None


def find_file(name):
    r = subprocess.run(['git', '-C', ROOT, 'ls-tree', '-r', '--name-only', BASE, 'crates/'],
                       capture_output=True, text=True, check=True).stdout.split('\n')
    return [p for p in r if p.endswith('/' + name) or p == name]


def stage_cites(spec_path):
    sec = section18(spec_path)
    check('cites: section 18 present', bool(sec))
    for m in re.finditer(r'`((?:[a-z_]+/)*[a-z_0-9]+\.rs):(\d+)(?:-(\d+))?`', sec):
        name, a, b = m.group(1), int(m.group(2)), int(m.group(3) or m.group(2))
        files = find_file(name)
        if not files:
            check(f'cite {m.group(0)}', False, 'no such file')
            continue
        texts = [(git_show(BASE, f) or '').split('\n') for f in files]
        n = max(len(t) for t in texts)
        check(f'cite {name}:{a}-{b}', b <= n and a <= b, f'{n} lines')
        anchor = CODE_ANCHORS.get((name.split('/')[-1], a, b))
        if anchor is not None:
            ok = any(anchor in '\n'.join(t[a - 1:b]) for t in texts)
            check(f'cite {name}:{a}-{b} anchor', ok, f'{anchor[:50]!r} not in range')
    # Every pinned code anchor must be cited (a pin with no cite is stale).
    for (fname, a, b) in CODE_ANCHORS:
        cited = re.search(r'`(?:[a-z_]+/)*' + re.escape(fname) + rf':{a}' + (rf'-{b}`' if b != a else '`'), sec)
        check(f'code anchor {fname}:{a}-{b} cited', cited is not None, 'pinned but not cited')
    # Spec self-cites.
    spec_lines = open(spec_path, encoding='utf-8').read().split('\n')
    seen = set()
    for m in re.finditer(r'`SPEC_refugium_mr1\.md:L(\d+)-(\d+)`', sec):
        rng = (int(m.group(1)), int(m.group(2)))
        seen.add(rng)
        anchor = SPEC_ANCHORS.get(rng)
        body = '\n'.join(spec_lines[rng[0] - 1:rng[1]])
        check(f'spec L{rng[0]}-{rng[1]}', anchor is not None and anchor in body,
              'no anchor pinned' if anchor is None else 'anchor not in range')
    check('spec anchors all cited', set(SPEC_ANCHORS) <= seen, str(sorted(set(SPEC_ANCHORS) - seen)))
    for m in re.finditer(r'`SPEC_w1t_mr_sitting_tui\.md:(\d+)`', sec):
        t = (git_show(BASE, 'design/SPEC_w1t_mr_sitting_tui.md') or '').split('\n')
        k = int(m.group(1))
        check(f'w1t spec L{k}', k <= len(t) and 'ST-CL-02' in t[k - 1], 'ST-CL-02 not on that line')
    rev_s = re.search(r'46-mr-sitting\.md@([0-9a-f]{7,}):L(\d+)`', sec)
    check('cites: mr-sitting manual cite present', bool(rev_s))
    if rev_s:
        sit = (git_show(rev_s.group(1), 'docs/manual/src/40-cli-reference/46-mr-sitting.md', TOOLKIT) or '').split('\n')
        k = int(rev_s.group(2))
        anchor = SITTING_ANCHORS.get((k, k))
        check(f'mr-sitting manual L{k}', anchor is not None and k <= len(sit) and anchor in sit[k - 1],
              'anchor not on that line')
    rev_m = re.search(r'45-mr\.md@([0-9a-f]{7,}):L', sec)
    check('cites: manual rev named', bool(rev_m))
    if not rev_m:
        return
    rev = rev_m.group(1)
    man = git_show(rev, 'docs/manual/src/40-cli-reference/45-mr.md', TOOLKIT)
    check(f'cites: manual at {rev} readable', man is not None)
    if man is None:
        return
    lines = man.split('\n')
    cited = set()
    for m in re.finditer(r'`(?:45-mr\.md@[0-9a-f]+:)?L(\d+)(?:-(\d+))?`', sec):
        cited.add((int(m.group(1)), int(m.group(2) or m.group(1))))
    for rng in sorted(cited):
        anchor = MANUAL_ANCHORS.get(rng)
        if anchor is None:
            check(f'manual L{rng[0]}-{rng[1]}', False, 'no anchor pinned in this gate')
            continue
        body = '\n'.join(lines[rng[0] - 1:rng[1]])
        check(f'manual L{rng[0]}-{rng[1]}', rng[1] <= len(lines) and anchor in body, 'anchor not in range')


def stage_quotes():
    for path, text in OLD_TEXTS:
        src = git_show(BASE, path) or ''
        check(f'quote {path}: {text[:50]!r}', text in src)


def stage_tests(tsv_path):
    rows = [l.rstrip('\n').split('\t') for l in open(tsv_path, encoding='utf-8') if l.strip() and not l.startswith('#')]
    names = {(r[0], r[1]) for r in rows}
    check(f'tests: {TSV_COUNT} distinct rows', len(names) == len(rows) == TSV_COUNT, f'{len(rows)} rows, {len(names)} distinct')
    for fn, path, cause in rows:
        src = git_show(BASE, path) or ''
        ok = re.search(r'\bfn\s+' + re.escape(fn) + r'\s*\(', src) is not None
        okc = all(c in CAUSES for c in cause.split('+'))
        check(f'tests: {path}::{fn}', ok and okc, 'fn not found' if not ok else 'bad cause')


def run_mr(args, stdin=b''):
    r = subprocess.run([MR, '--network', 'signet'] + args, input=stdin, capture_output=True)
    return r.returncode, r.stdout.decode('utf-8', 'replace'), r.stderr.decode('utf-8', 'replace')


def card_from(out):
    lines = out.split('\n')
    for i, l in enumerate(lines):
        if l.startswith('card:'):
            return lines[i + 1].replace(' ', '').strip()
    return None


def fixtures(d):
    pre = ['create', '--template-preset', 'owner-heir', '--height', '300000', '--time', '1700000000',
           '--accept-tip', '--no-other-cards-on-these-paths', '--preset', 'none', '--seat-map', 'A,P',
           '--role', 'alice=creator:A,P']
    seeds_in = f'{SEED_A}\n{SEED_Z}\n\nTREZOR\nTREZOR\n'.encode()
    cards = {}
    rc, out, err = run_mr(pre + ['--keys', f'@0={K0}', f'@1={K1}', '--seeds', '-', '--passphrase', '1=-'], seeds_in)
    cards['CARD_FP'] = card_from(out)
    rc, out, err = run_mr(pre + ['--keys', f'@0={K0}', f'@1={K1}', '--seeds', '-', '--passphrase', '1=-',
                                 '--no-fingerprints'], seeds_in)
    cards['CARD_NOFP'] = card_from(out)
    z0 = '[00000000/' + K0.split('/', 1)[1]
    z1 = '[00000000/' + K1.split('/', 1)[1]
    rc, out, err = run_mr(pre + ['--keys', f'@0={z0}', f'@1={K1}', '--accept-typed-letter', '@0',
                                 '--accept-typed-letter', '@1'])
    cards['CARD_ZERO'] = card_from(out)
    rc, out, err = run_mr(pre + ['--keys', f'@0={K0}', f'@1={z1}', '--accept-typed-letter', '@0',
                                 '--accept-typed-letter', '@1'])
    cards['CARD_MIX'] = card_from(out)
    base = pre[:pre.index('--seat-map')]
    typed = ['--accept-typed-letter', '@0', '--accept-typed-letter', '@1']
    rc, out, err = run_mr(base + ['--seat-map', 'P,A', '--role', 'alice=creator:A,P', '--keys', f'@0={KZX0}',
                                  f'@1={KA1}'] + typed)
    cards['CARD_PA'] = card_from(out)
    rc, out, err = run_mr(base + ['--seat-map', 'A,A', '--role', 'alice=creator:A#00000000,A#88bca92b', '--keys',
                                  f'@0={z0}', f'@1={KA1}'] + typed)
    cards['CARD_AZ'] = card_from(out)
    rc, out, err = run_mr(base + ['--seat-map', 'A,A', '--role', 'alice=creator:A', '--keys', f'@0={K0}',
                                  f'@1={KA1}', '--no-fingerprints'] + typed)
    cards['CARD_AA'] = card_from(out)
    files = {
        'F_TREZOR_NL': b'TREZOR\n', 'F_TREZOR': b'TREZOR', 'F_TREZOR_CRLF': b'TREZOR\r\n',
        'F_TREZOR_2NL': b'TREZOR\n\n', 'F_EMPTY': b'', 'F_NL': b'\n', 'F_BOM': b'\xef\xbb\xbfTREZOR',
        'F_NOTUTF8': b'\xff', 'F_X': b'x',
        'F_LONG': b'x' * 101, 'F_100': b'x' * 100, 'F_NONASCII': 'TRÉZOR'.encode(),
        'F_LONG_NONASCII': ('É' + 'x' * 100).encode(), 'F_SP_TREZOR': b' TREZOR\n',
    }
    paths = {}
    for k, v in files.items():
        p = os.path.join(d, k)
        with open(p, 'wb') as f:
            f.write(v)
        paths[k] = p
    paths['F_MISSING'] = os.path.join(d, 'no-such-file')
    return cards, paths


def red_rows(spec_path):
    sec = section18(spec_path)
    a = sec.find('<!-- gate:red -->')
    b = sec.find('<!-- /gate:red -->')
    rows = []
    for line in sec[a:b].split('\n'):
        if not line.startswith('| pp_rv_'):
            continue
        cells = [c.strip() for c in line.strip().strip('|').split(' | ')]
        rows.append(cells)
    return rows


def eval_checks(spec, rc, out, err):
    fails = []
    for c in [x.strip() for x in spec.split(';;')]:
        if c.startswith('rc='):
            ok = rc == int(c[3:])
        elif c.startswith('err1~'):
            ok = err.count(c[5:]) == 1
        elif c.startswith('err!~'):
            ok = c[5:] not in err
        elif c.startswith('out!~'):
            ok = c[5:] not in out
        elif c.startswith('outw!~'):
            ok = c[6:] not in ' '.join(out.split())
        elif c.startswith('outw~'):
            ok = c[5:] in ' '.join(out.split())
        elif c.startswith('err~'):
            ok = c[4:] in err
        elif c.startswith('out~'):
            ok = c[4:] in out
        else:
            ok = False
        if not ok:
            fails.append(c[:70])
    return fails


def stage_red(spec_path):
    check(f'red: MR {MR} exists', os.path.exists(MR))
    if not os.path.exists(MR):
        return
    rows = red_rows(spec_path)
    check('red: rows found', len(rows) == RED_ROWS, f'{len(rows)} rows, not {RED_ROWS}')
    with tempfile.TemporaryDirectory(dir='/scratch/cache') as d:
        cards, paths = fixtures(d)
        check('red: seven fixture cards made', len(cards) == 7 and all(cards.values()),
              str({k: bool(v) for k, v in cards.items()}))
        tip = ['--height', '300000', '--time', '1700000000']
        for row in rows:
            if len(row) != 5:
                check(f'red {row[0]}', False, f'{len(row)} cells')
                continue
            name, argstr, stdin, today, expected = row
            args = []
            for t in argstr.split():
                if t in cards:
                    args.append(cards[t])
                elif t == 'TIP':
                    args += tip
                elif t == 'TIPA':
                    args += tip + ['--accept-tip']
                elif t == 'SL_A':
                    args.append(SL_A)
                elif t == 'K0':
                    args.append(K0)
                elif t == 'PLATE_K0':
                    args.append(PLATE_K0)
                elif t == 'SC_MIX0':
                    args.append(SC_MIX0)
                elif '=F_' in t:
                    k, f = t.split('=', 1)
                    args.append(f'{k}={paths[f]}')
                else:
                    args.append(t)
            data = (stdin.replace('{AB}', SEED_AB).replace('{A}', SEED_A).replace('{Z}', SEED_Z)
                    .replace('{L}', SEED_L))
            data = data.encode().decode('unicode_escape').encode('latin-1')
            rc, out, err = run_mr(args, data)
            tf = eval_checks(today, rc, out, err)
            ef = eval_checks(expected, rc, out, err)
            check(f'red {name}: today holds', not tf, f'rc={rc}; failed {tf}; err={err.strip()[-200:]!r}')
            check(f'red {name}: expected fails today', bool(ef), 'expected already holds')


def self_test():
    caught = []
    with tempfile.TemporaryDirectory(dir='/scratch/cache') as d:
        spec = open(SPEC, encoding='utf-8').read()
        # 1. a cite past its file's end
        bad = os.path.join(d, 'spec1.md')
        open(bad, 'w').write(spec.replace('`seating.rs:4116`@' + BASE, '`seating.rs:999999`@' + BASE, 1))
        before = len(results)
        stage_cites(bad)
        caught.append(('cites', not all(results[before:])))
        # 2. a changed old text
        before = len(results)
        OLD_TEXTS.append(('crates/mr-codec/src/error.rs', 'take no passphrase yet: if seed {seed} has one, leave it OUT'))
        stage_quotes()
        OLD_TEXTS.pop()
        caught.append(('quotes', not all(results[before:])))
        # 3. a renamed TSV test
        tsv = open(TSV, encoding='utf-8').read().split('\n')
        for i, l in enumerate(tsv):
            if l and not l.startswith('#'):
                tsv[i] = 'renamed_' + l
                break
        bad_tsv = os.path.join(d, 'tests.tsv')
        open(bad_tsv, 'w').write('\n'.join(tsv))
        before = len(results)
        stage_tests(bad_tsv)
        caught.append(('tests', not all(results[before:])))
        # 4. a changed Today text
        bad = os.path.join(d, 'spec4.md')
        open(bad, 'w').write(spec.replace('err~seed 1 is tried there as a candidate', 'err~seed 1 is TRIED there as a candidate', 1))
        before = len(results)
        stage_red(bad)
        caught.append(('red', not all(results[before:])))
    del results[:]
    for st, ok in caught:
        print(f"SELF-TEST {st}: {'caught' if ok else 'NOT caught'}")
    return 0 if all(ok for _, ok in caught) else 1


def main(argv):
    if len(argv) != 1:
        print('usage: spec_gate_mr_read_verbs.py cites|quotes|tests|red|all|--self-test', file=sys.stderr)
        return 2
    st = argv[0]
    if st == '--self-test':
        return self_test()
    stages = {'cites': lambda: stage_cites(SPEC), 'quotes': stage_quotes, 'tests': lambda: stage_tests(TSV),
              'red': lambda: stage_red(SPEC)}
    if st == 'all':
        for k in ('cites', 'quotes', 'tests', 'red'):
            print(f'== stage {k}')
            stages[k]()
    elif st in stages:
        print(f'== stage {st}')
        stages[st]()
    else:
        print(f'unknown stage {st!r}', file=sys.stderr)
        return 2
    n_fail = results.count(False)
    print(f'GATE: {"PASS" if n_fail == 0 else "FAIL"} ({len(results)} checks, {n_fail} failed)')
    return 0 if n_fail == 0 else 1


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
