# W-14 design §8.6 coverage check (builder r2 rows 2.12-2.15, 6.1; r4:
# builder r3 rows 2.10-2.12, 2.14, 2.15, 6.6 and the per-root
# `--root-letters`, MD33 (c) with MD37 (a); r5: the no-card heading
# "not checked against any card" (builder r4 rows 2.12, 6.10) and the
# `--role` synopsis' token list (builder r4 row 2.10); r6: the role
# grammar's token list, "two roles with one name" and "one per participant"
# (builder r5 row 2.10, TX2) and the texts keying a card mode on an `heir`
# role (builder r5 row 5.3, MD48 (a))).
#
# Usage, from the repository root:
#   python3 -I design/w14-tools/sites.py            # summary and every uncovered hit
#   python3 -I design/w14-tools/sites.py --all      # every hit with the row that covers it
#
# It searches the mr spec (design/SPEC_refugium_mr1.md, §1 to the end) for the
# texts W-14 makes false or changes, with whitespace runs (line wraps)
# matched by \s+, and reports, for each hit, the §8.6 row of
# design/DESIGN_w14_refugium_roles_seeds.md, or of §8.11's spec table,
# whose "Lines" cell holds the hit's line (an "Lnnn" or "Lnnn-mmm" token).
# A hit no row holds is UNCOVERED. Exit status 1 when any hit is uncovered.
#
# What it does not cover: a site whose words match none of the patterns
# below (a reviewer reads the rows' "Change" cells), and whether a row's
# change text is right. Lines before §1 (L1-L10328: status, history and
# errata) are not searched; the history row of §8.6 names the ones W-14
# touches. It reads the spec only: code, test, vector, GUI and manual sites
# are counted by counts.py and rootletters.py, and listed in §8.2, §8.8,
# §8.9 and §8.11 by hand from their output.
import re
import sys

SPEC = 'design/SPEC_refugium_mr1.md'
DESIGN = 'design/DESIGN_w14_refugium_roles_seeds.md'
FIRST = 10329  # "## 1. Goal"

PATTERNS = [
    ('index line "root … made letters"', r'(?<!root-)made\s+letters'),
    ('"this root makes letters" (G14)', r'makes\s+letters'),
    ('mask refusals and checks',
     r'mask\s+refusals?|mask\s+does\s+not\s+list|mask\s+lists|\bT11m\b|\bT4m\b'
     r'|disjoint[- ]masks?|masks\s+must\s+be\s+disjoint|-in-mask|mask\s+checks?'),
    ('root "first card only"',
     r'first\s+card\s+only|give\s+(?:it|this)\s+to\s+`create`'
     r'|same\s+(?:old\s+)?root\s+is\s+never\s+given|root\s+is\s+given\s+to\s+`create`\s+only'),
    ('later cards "ordinary seeds" (R-Q3)',
     r'with\s+ordinary\s+seeds|are\s+ordinary\s+seeds|gets\s+an\s+ordinary\s+seed'
     r'|filled\s+by\s+an\s+\*\*ordinary\s+seed\*\*'),
    ('65,536 / 39,321,600 / "suggested Δ"', r'65,?536|65_536|39,321,600|suggested\s+(?:Δ|delta)'),
    ('printed `mr child --check --network`', r'`mr\s+child\s+--check\s+--network'),
    ('AT21 (deleted) and its cross-references', r'\bAT21\b'),
    ('floor flag (MD26 (b))', r'floor\s+flag|reserved\s+flag\s+set'),
    ('role refusal and tokens (§2.2)', r'unknown\s+role|no\s+new\s+tokens'),
    ('horizon 11 … 31, 5 bits', r'11\s+…\s+31|horizon\s+5\s+bits|5\s+bits,\s+whole\s+years'),
    ('`--root-letters` (MD33 (c), MD37 (a))', r'--root-letters'),
    ('"the seeds it made" / "the letters a plate makes"', r'seeds\s+it\s+made|letters\s+a\s+plate\s+makes'),
    ('bare `mr child --network` (no `--letters`)', r'`mr\s+child\s+--network\s+(?:NET|<net>)`'),
    ('"not checked against any card" (builder r4 row 2.12)', r'not\s+checked\s+against\s+any\s+card'),
    ('the `--role` synopsis token list (builder r4 row 2.10)', r'creator\|heir\|cosigner'),
    ('role grammar "the role is `creator` …" (builder r5 row 2.10)', r'the\s+role\s+is\s+`creator`'),
    ('"two roles with one name" (MD45 (a))', r'two\s+roles\s+with\s+one\s+name'),
    ('"one per participant" (MD45 (a))', r'one\s+per\s+participant'),
    ('a card mode keyed on an `heir` role (MD48 (a))',
     r"heir\s+role'?s\s+card\s+mode|each\s+heir\s+role\s+has|names\s+no\s+heir\s+role"
     r"|for\s+heir\s+<name>|heir\s+role\s+not\s+named|heir\s+<name>\s+already\s+has"),
]


def rows():
    text = open(DESIGN, encoding='utf-8').read()
    sec = text.split('### 8.6 ', 1)[1].split('### 8.7 ', 1)[0]
    if '### 8.11 ' in text:
        # §8.11's spec table only: it ends at its first blank line after the header
        s11 = text.split('### 8.11 ', 1)[1].split('\n### ', 1)[0]
        part = s11.split('| Section | Lines |', 1)
        if len(part) == 2:
            sec += '\n| Section | Lines |' + part[1].split('\n\n', 1)[0]
    out = []
    for line in sec.splitlines():
        if not line.startswith('| ') or line.startswith('| Section') or line.startswith('|---'):
            continue
        cells = [c.strip() for c in line.strip('|').split(' | ')]
        name, lines = cells[0], cells[1]
        for a, b in re.findall(r'L(\d+)(?:-(\d+))?', lines):
            out.append((int(a), int(b or a), name))
    return out


def main():
    spec = open(SPEC, encoding='utf-8').read()
    starts = [0]
    for m in re.finditer('\n', spec):
        starts.append(m.end())

    def line_of(pos):
        lo, hi = 0, len(starts) - 1
        while lo < hi:
            mid = (lo + hi + 1) // 2
            if starts[mid] <= pos:
                lo = mid
            else:
                hi = mid - 1
        return lo + 1

    rr = rows()
    show_all = '--all' in sys.argv
    total = covered = 0
    uncovered = []
    for label, pat in PATTERNS:
        seen = set()
        for m in re.finditer(pat, spec):
            ln = line_of(m.start())
            if ln < FIRST or ln in seen:
                continue
            seen.add(ln)
            total += 1
            hit = [n for a, b, n in rr if a <= ln <= b]
            if hit:
                covered += 1
                if show_all:
                    print(f'L{ln}\t{label}\t{hit[0]}')
            else:
                uncovered.append((ln, label, spec.splitlines()[ln - 1].strip()[:100]))
        if not show_all:
            print(f'{label}: {len(seen)} lines')
    print(f'{total} hit lines: {covered} in a §8.6 or §8.11 row, {len(uncovered)} uncovered')
    for ln, label, t in sorted(uncovered):
        print(f'UNCOVERED L{ln}\t{label}\t{t}')
    return 1 if uncovered else 0


if __name__ == '__main__':
    sys.exit(main())
