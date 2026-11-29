#!/usr/bin/env python3
"""Apply one source substitution in an owned lane, run the targeted tests, restore.
usage: mutate.py <lane#> <mutants-file.py> <name>...   (mutants-file defines M = {name: dict(file, old, new, scope)})"""
import importlib.util, os, subprocess, sys, re, json
from pathlib import Path
R = Path('/scratch/code/shibboleth/mr-w14s2-r1s2-scratch')
lane, mfile, *names = sys.argv[1:]
spec = importlib.util.spec_from_file_location('m', mfile); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
src = R / f'lane{lane}'; tgt = R / f'target{lane}'
env = os.environ.copy()
env['PATH'] = '/home/bcg/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:/home/bcg/.cargo/bin:' + env['PATH']
env.update(CARGO_TARGET_DIR=str(tgt), CARGO_TERM_COLOR='never', CARGO_BUILD_JOBS='4')
def run(args, out):
    with open(out, 'wb') as f:
        return subprocess.run(args, cwd=src, env=env, stdout=f, stderr=subprocess.STDOUT).returncode
def summarize(log):
    t = Path(log).read_text(errors='replace')
    fails = sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \(\s*\d+/\d+\) (\S+ \S+)', t, re.M)))
    comp = 'error[' in t or 'could not compile' in t
    summ = re.findall(r'Summary.*', t)
    msgs = re.findall(r"panicked at [^\n]*\n([^\n]*)", t)
    return fails, comp, summ[-1:] , msgs
for name in names:
    d = m.M[name]; f = src / 'crates/mr-codec/src' / d['file']
    orig = f.read_text(); n = orig.count(d['old'])
    assert n == 1, (name, 'anchor count', n)
    outdir = R / 'results' / name; outdir.mkdir(parents=True, exist_ok=True)
    (outdir / 'patch.json').write_text(json.dumps({k: d[k] for k in ('file','old','new')}, indent=1))
    scope = d.get('scope', 'pub')
    try:
        f.write_text(orig.replace(d['old'], d['new']))
        res = {}
        if scope in ('pub', 'both'):
            tb = os.environ.get('TESTBIN','codec_tests')
            if tb == 'both-new':
                targs = ['--test','w14s2','--test','r1s2']; filt = 'test(/w14s2_plan/) | test(/probe_/)'
            else:
                targs = ['--test',tb]; filt = 'test(/w14s2_plan/)'
            rc = run(['cargo','nextest','run','--locked','--offline','-p','mr-codec',*targs,'-E',filt,'--no-fail-fast','--status-level','all','--final-status-level','fail'], outdir/'pub.log')
            res['pub'] = (rc,) + summarize(outdir/'pub.log')
        if scope in ('lib', 'both'):
            rc = run(['cargo','nextest','run','--locked','--offline','-p','mr-codec','--lib','-E','test(/plan_analysis/)','--no-fail-fast','--status-level','all','--final-status-level','fail'], outdir/'lib.log')
            res['lib'] = (rc,) + summarize(outdir/'lib.log')
        if scope == 'extra':
            rc = run(['cargo','nextest','run','--locked','--offline','-p','mr-codec','--test',os.environ.get('TESTBIN','codec_tests'),'-E',d['filter'],'--no-fail-fast','--status-level','all','--final-status-level','fail'], outdir/'extra.log')
            res['extra'] = (rc,) + summarize(outdir/'extra.log')
    finally:
        f.write_text(orig)
    line = f"## {name}\n" + "\n".join(f"  {k}: rc={v[0]} compile_error={v[2]} fails={v[1]}\n     {v[3]}" for k, v in res.items())
    (outdir / 'summary.txt').write_text(line + '\n')
    print(line, flush=True)
