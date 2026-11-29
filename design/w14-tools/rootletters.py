# W-14 design r4, §8.11: every site the per-root `--root-letters` reaches
# (MD33 (c) with MD37 (a), MD35 (b)'s `none`; RF L216).
#
# Usage, from the repository root:
#   python3 -I design/w14-tools/rootletters.py          # counts
#   python3 -I design/w14-tools/rootletters.py --list   # counts, then every line
#
# It counts, by plain text search for `--root-letters` (and, in code and
# tests, any identifier containing `root_letters`, such as `root_letters_list`):
#   - the mr spec (design/SPEC_refugium_mr1.md): every line, and the lines
#     from §1 on (L10329; earlier lines are status, history and errata);
#   - TRACE rows (lines starting "| ");
#   - code under crates/*/src (lines naming the flag; lines naming the
#     identifier; files);
#   - test files under crates/*/tests (.rs) and vector files
#     (crates/*/tests/vectors);
#   - the GUI, refugium-wallet origin/main, and the toolkit manual's `mr`
#     chapter, mnemonic-toolkit origin/master
#     docs/manual/src/40-cli-reference/45-mr.md, both read with `git grep`
#     on the sibling checkouts ../refugium-wallet and ../mnemonic-toolkit.
# What it does not cover: a site that names the letters without the flag
# or identifier (e.g. "root letters" in prose: sites.py's index-line class
# finds the quoted index line), and whether §8.11's new text is right.
# Spec lines are line hits, not wrap-matched: the flag never wraps inside.
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
SPEC = os.path.join(ROOT, 'design/SPEC_refugium_mr1.md')
TRACE = os.path.join(ROOT, 'design/TRACE_mr_v0_1.md')
FIRST = 10329
FLAG = re.compile(r'--root-letters')
IDENT = re.compile(r'root_letters')


def files(base, exts):
    out = []
    for crate in sorted(os.listdir(os.path.join(ROOT, 'crates'))):
        d = os.path.join(ROOT, 'crates', crate, base)
        for dp, _, fs in os.walk(d):
            for f in fs:
                if f.endswith(exts):
                    out.append(os.path.join(dp, f))
    return sorted(out)


def hits(paths, rx):
    out = []
    for p in paths:
        with open(p, encoding='utf-8') as fh:
            for i, l in enumerate(fh, 1):
                if rx.search(l):
                    out.append((os.path.relpath(p, ROOT), i, l.rstrip('\n')))
    return out


def gitgrep(repo, ref, path):
    r = subprocess.run(['git', '-C', os.path.join(ROOT, '..', repo), 'grep', '-n', '-e', '--root-letters',
                        '-e', 'root_letters', ref, '--'] + path, capture_output=True, text=True)
    if r.returncode not in (0, 1):
        sys.exit(f'git grep in {repo} failed: {r.stderr}')
    return [l for l in r.stdout.splitlines() if l]


def main():
    show = '--list' in sys.argv
    spec = open(SPEC, encoding='utf-8').read().splitlines()
    sp_all = [(i, l) for i, l in enumerate(spec, 1) if FLAG.search(l)]
    sp = [(i, l) for i, l in sp_all if i >= FIRST]
    tr = [l for l in open(TRACE, encoding='utf-8') if l.startswith('| ') and FLAG.search(l)]
    src = files('src', ('.rs', '.in'))
    c_flag = hits(src, FLAG)
    c_id = hits(src, IDENT)
    c_files = sorted({f for f, _, _ in c_flag + c_id})
    tests = [p for p in files('tests', ('.rs',))]
    t_hits = hits(tests, re.compile(FLAG.pattern + '|' + IDENT.pattern))
    t_files = sorted({f for f, _, _ in t_hits})
    vec = [p for p in files('tests', ('.json',)) if '/vectors/' in p]
    v_hits = hits(vec, re.compile(r'root-letters|root_letters'))
    v_files = sorted({f for f, _, _ in v_hits})
    gui = gitgrep('refugium-wallet', 'origin/main', [])
    man = gitgrep('mnemonic-toolkit', 'origin/master', ['docs/manual/src/40-cli-reference/45-mr.md'])
    print(f'spec lines naming --root-letters: {len(sp)} from §1 on (L{FIRST}), {len(sp_all)} in all')
    print(f'TRACE rows naming --root-letters: {len(tr)}')
    print(f'code, crates/*/src: {len(c_flag)} lines name the flag, {len(c_id)} an identifier containing root_letters, in {len(c_files)} files')
    print(f'tests, crates/*/tests (.rs): {len(t_hits)} lines in {len(t_files)} files')
    print(f'vectors, crates/*/tests/vectors: {len(v_hits)} lines in {len(v_files)} files')
    print(f'GUI, refugium-wallet origin/main: {len(gui)} lines ('
          f'{sum(1 for l in gui if ".md:" in l)} spec, {sum(1 for l in gui if "/tests/" in l)} test, '
          f'{sum(1 for l in gui if ".md:" not in l and "/tests/" not in l)} other)')
    print(f'toolkit manual 45-mr.md, mnemonic-toolkit origin/master: {len(man)} lines')
    if show:
        print('\n# spec')
        for i, l in sp:
            print(f'L{i}\t{l.strip()[:110]}')
        print('\n# code files')
        for f in c_files:
            ls = sorted({i for g, i, _ in c_flag + c_id if g == f})
            print(f'{f}:{",".join(map(str, ls))}')
        print('\n# test files')
        for f in t_files:
            ls = [i for g, i, _ in t_hits if g == f]
            print(f'{f}:{",".join(map(str, ls))}')
        print('\n# vector files')
        for f in v_files:
            print(f)
        print('\n# GUI')
        for l in gui:
            print(l[:160])
        print('\n# manual')
        for l in man:
            print(l.split(':', 3)[2])


if __name__ == '__main__':
    main()
