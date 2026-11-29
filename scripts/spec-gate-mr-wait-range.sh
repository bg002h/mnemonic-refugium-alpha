#!/usr/bin/env bash
# scripts/spec-gate-mr-wait-range.sh -- check what design/SPEC_refugium_mr1.md
# section 17 (block waits, errata E88) and design/mr-wait-range-tests.tsv state
# against a planted build: a scratch copy of this checkout's crates with
# section 17 applied and the tests re-expected (PLANT), and a copy of the code
# before it with the section's two behaviour rows added (BASE, --red only).
#
# What it does (one PASS/FAIL line each; exit 0 iff all pass):
#   forms     every "<N> blocks (<A> to <B> <unit>)" in section 17, section
#             6's *Block waits* bullet and the "Since errata E88" pointers
#             equals the model below;
#   table     every row between <!-- gate:bwt-table --> and its end: the text
#             equals this script's model of item 1 (A = N*540 s down, B =
#             N*660 s up, unit by A, commas), and `(N, "text")` is in PLANT's
#             m9_guard::e88_blocks_wait_text_table;
#   examples  every `example: <file>::<test> | <text>` line: <text> is in that
#             test's body in PLANT (comments and line continuations removed);
#             every `vector: <path> | <text>`: <text> is in PLANT's file;
#   tsv       design/mr-wait-range-tests.tsv: 89 distinct tests; each test's
#             fn exists in this checkout and in PLANT; each non-empty old
#             string is in this checkout's body, each non-empty new string in
#             PLANT's body;
#   runs      PLANT: every example test and every TSV test, run by exact name
#             (`cargo nextest run --locked`, PLANT's own target), passes, but
#             the three captured-base tests (fj1_guard, fj2_guard, fj3_kits),
#             which must fail (their `g_unstage_e88` is not planted);
#   files     the vector, snapshot and golden files that differ between this
#             checkout and PLANT are exactly the ones section 17 names;
#   cites     every `<file>.rs:N` or `:N-M` in section 17 names a file under
#             crates/ with at least that many lines;
#   manual    every `45-mr.md@<rev>:L<n>` cite exists at that toolkit rev
#             (TOOLKIT, default /scratch/code/shibboleth/mnemonic-toolkit).
# --red BASE: runs section 17's two behaviour rows in BASE by exact name and
#   requires both to FAIL, with their today-texts ("after 12 days"; "less than
#   1 hour"), then adds the table row to a temporary copy of BASE's m9_guard.rs
#   and requires the codec test build to fail with E0432 (no
#   `blocks_wait_text`); the copy is restored after.
# --self-test: plants, each into a copy of the spec or TSV, one table text
#   changed, one example text changed, one TSV new string changed, one
#   block-wait form in a manual line changed, one cite past its file's end;
#   each must fail the checks. Exit 0 iff all five are caught.
#
# What it does NOT cover: that PLANT's code is the build (it is scratch; the
# build writes its own); item 2's tie rule beyond one path at two sites
# (`e88_tie_reading_block_lock`: `opens_soon` and `single_key_lines`; the
# hot/cold refusal's and the cold owner kit line's ties are not run);
# `g_unstage_e88` (not planted, so the three captured-base tests are only
# seen failing, by E88 forms alone, in the log the author read); the far-lock
# note's reached-height branch and the time-axis texts that item 4 keeps
# beyond `e88_far_lock_time_axis_height_sets`'s one time-lock case (only the
# full-suite pass); the new rows' RED (--red runs only the first two
# behaviour rows); errata E89 (`api_first_epoch_none` is neither a TSV nor
# an example test); TRACE rows and Rule cells (the build writes them); the
# toolkit manual's new wording (only that the cited lines exist); prose,
# the site table's "Today" column beyond the TSV's old strings, and CI.
#
# usage: bash scripts/spec-gate-mr-wait-range.sh [--self-test | --red BASE] PLANT
set -euo pipefail
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
mode=check
base=
case "${1:-}" in
  --self-test) mode=self; shift ;;
  --red) mode=red; base=$2; shift 2 ;;
esac
plant=${1:?usage: spec-gate-mr-wait-range.sh [--self-test | --red BASE] PLANT}
spec=${SPEC:-$root/design/SPEC_refugium_mr1.md}
tsv=${TSV:-$root/design/mr-wait-range-tests.tsv}
toolkit=${TOOLKIT:-/scratch/code/shibboleth/mnemonic-toolkit}
export PATH=$HOME/.cargo/bin:$PATH

py_checks() { # $1 spec, $2 tsv, $3 "static" or "all"
  python3 -I - "$1" "$2" "$root" "$plant" "$toolkit" "$3" <<'PY'
import os, re, subprocess, sys
spec, tsv, root, plant, toolkit, what = sys.argv[1:7]
s = open(spec, encoding='utf-8').read()
i = s.index('\n## 17. Block waits')
sec = s[i:]
fails = 0
def report(ok, name, detail=''):
    global fails
    print(('PASS ' if ok else 'FAIL ') + name + (': ' + detail if detail and not ok else ''))
    if not ok: fails += 1
def bw(n):
    lo, hi = n * 540, n * 660
    u, p = ('days', 86400) if lo >= 86400 else (('hours', 3600) if lo >= 3600 else ('minutes', 60))
    a, b = lo // p, -(-hi // p)
    return ('1 block' if n == 1 else f'{n:,} blocks') + f' ({a:,} to {b:,} {u})'
def body(path, fn):
    src = open(path, encoding='utf-8').read()
    m = re.search(r'\bfn ' + re.escape(fn) + r'\s*\(', src)
    if not m: return None
    j = src.index('{', m.end()); d = 0
    while True:
        c = src[j]
        if c == '{': d += 1
        elif c == '}':
            d -= 1
            if d == 0: break
        j += 1
    b = src[m.start():j + 1]
    b = re.sub(r'(?m)^\s*//.*$', '', b)
    return re.sub(r'\\\n\s*', '', b)
def test_file(r, name):
    f = name.split('::')[0]
    for crate in ('mr-cli', 'mr-codec'):
        p = os.path.join(r, 'crates', crate, 'tests', f + '.rs')
        if os.path.exists(p): return p
    return None
# table
t = re.search(r'<!-- gate:bwt-table -->(.*?)<!-- /gate:bwt-table -->', sec, re.S)
report(t is not None, 'table: block present')
pb = body(os.path.join(plant, 'crates/mr-codec/tests/m9_guard.rs'), 'e88_blocks_wait_text_table') or ''
rows = re.findall(r'^\| (\d+) \| ([^|]+?) \|$', t.group(1) if t else '', re.M)
report(len(rows) >= 10, 'table: rows', str(len(rows)))
for n, txt in rows:
    n = int(n)
    report(bw(n) == txt, f'table {n}: model', f'{bw(n)!r} != {txt!r}')
    lit = f'{n:_}' if n >= 1000 else str(n)
    report(f'({lit}, "{txt}")' in pb, f'table {n}: in the planted row')
# forms: every printed block-wait form in section 17, the E88 bullet of section 6
# and errata E88's spec pointers equals the model
j = s.index('  - *Block waits* (*default*, errata E88')
scope = sec + s[j:s.index('\n  - *Thousands separators*', j)]
scope += ''.join(m.group(0) for m in re.finditer(r'Since errata E88[^\n]*(?:\n(?!\n)[^\n]*){0,6}', s))
forms = re.findall(r'(1 block|(\d{1,3}(?:,\d{3})*) blocks) \((\d[\d,]*) to (\d[\d,]*) (days|hours|minutes)\)', scope)
report(len(forms) >= 40, 'forms: count', str(len(forms)))
for whole, n, a, b, u in forms:
    N = 1 if whole == '1 block' else int(n.replace(',', ''))
    got = f'{whole} ({a} to {b} {u})'
    report(bw(N) == got, f'form {got}', f'model {bw(N)!r}')
# examples
ex = re.findall(r'^example: (\S+) \| (.*)$', sec, re.M)
vec = re.findall(r'^vector: (\S+) \| (.*)$', sec, re.M)
report(len(ex) >= 16, 'examples: count', str(len(ex)))
names = set()
for name, txt in ex:
    names.add(name)
    p = test_file(plant, name)
    b = body(p, name.split('::')[1]) if p else None
    report(b is not None and txt in b, f'example {name}', txt[:80])
for path, txt in vec:
    p = os.path.join(plant, path)
    report(os.path.exists(p) and txt in open(p, encoding='utf-8').read(), f'vector {path}')
# tsv
lines = open(tsv, encoding='utf-8').read().rstrip('\n').split('\n')
report(lines[0].split('\t')[0] == 'test', 'tsv: header')
rows = [l.split('\t') for l in lines[1:]]
tests = sorted({r[0] for r in rows})
report(len(tests) == 89, 'tsv: 89 tests', str(len(tests)))
for r in rows:
    name, old, new = (r + ['', ''])[:3]
    old = old.replace('\\n', '\n'); new = new.replace('\\n', '\n')
    pr, pp = test_file(root, name), test_file(plant, name)
    br = body(pr, name.split('::')[1]) if pr else None
    bp = body(pp, name.split('::')[1]) if pp else None
    ok = br is not None and bp is not None and (not old or old in br) and (not new or new in bp)
    report(ok, f'tsv {name}', (old or new)[:70])
# cites
for f, a, b in re.findall(r'`(?:[a-z0-9_/]+/)?([a-z0-9_]+\.rs):(\d+)(?:-(\d+))?', sec):
    hits = subprocess.run(['git', '-C', root, 'ls-files', '*/' + f], capture_output=True, text=True).stdout.split()
    hits = [h for h in hits if h.startswith('crates/')]
    n = int(b or a)
    ok = any(sum(1 for _ in open(os.path.join(root, h), encoding='utf-8')) >= n for h in hits)
    report(ok, f'cite {f}:{a}' + (f'-{b}' if b else ''))
revs = set(re.findall(r'45-mr\.md@([0-9a-f]+):L', sec))
report(len(revs) == 1, 'manual: one toolkit rev', str(revs))
rev = revs.pop() if revs else 'HEAD'
out = subprocess.run(['git', '-C', toolkit, 'show', f'{rev}:docs/manual/src/40-cli-reference/45-mr.md'], capture_output=True, text=True)
mlines = len(out.stdout.split('\n')) if out.returncode == 0 else 0
for a, b in re.findall(r'`(?:45-mr\.md@[0-9a-f]+:)?L(\d+)(?:-(\d+))?`', sec):
    report(mlines >= int(b or a), f'manual 45-mr.md@{rev}:L{a}' + (f'-{b}' if b else ''))
names.add('m9_guard::e88_blocks_wait_text_table')
if what == 'all':
    open(os.environ['GATE_RUN_LIST'], 'w').write('\n'.join(sorted(names | set(tests))) + '\n')
print(f'py checks: {fails} failed')
sys.exit(1 if fails else 0)
PY
}

files_check() {
  local want got
  want=$(printf '%s\n' \
    crates/mr-codec/tests/vectors/m10a_hotcold_vec_or_d_pkh_older144_refused.json \
    crates/mr-codec/tests/vectors/m10a_hotcold_vec_sigma_in_both_refused.json \
    crates/mr-codec/tests/vectors/m10a_hotcold_vec_thresh_same_seed_refused.json \
    crates/mr-codec/tests/vectors/m10a_hotcold_vec_time_older2016_tie_refused.json \
    crates/mr-codec/tests/vectors/m10a_kit_vec_heir_older2400_passes.json \
    crates/mr-codec/tests/vectors/m10a_kit_vec_or_i_older5000.json \
    crates/mr-cli/tests/snapshots/cli_tests__m11_golden__current_three_older.snap \
    crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_hot_compromised_for_spend.snap \
    crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_hot_reminder.snap \
    crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_oh_for_spend_slot1.snap \
    crates/mr-cli/tests/snapshots/cli_tests__m12_golden__export_try_seatings.snap \
    crates/mr-cli/tests/snapshots/gs__create_height31_out.txt \
    crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt \
    crates/mr-cli/tests/snapshots/m13a_fold_r5__decaying_create.txt \
    crates/mr-cli/tests/snapshots/m13a_fold_r5__nums_create.txt \
    crates/mr-cli/tests/snapshots/m13a_fold_r5__older12_create.txt \
    crates/mr-cli/tests/snapshots/m13a_fold_r5__stress_create.txt \
    crates/mr-cli/tests/snapshots/pe__create_height8_out.txt | sort)
  got=$( (cd "$root" && for d in crates/mr-codec/tests/vectors crates/mr-cli/tests/snapshots; do
      for f in "$d"/* "$plant/$d"/*; do echo "$d/$(basename "$f")"; done; done) | sort -u |
    while read -r f; do cmp -s "$root/$f" "$plant/$f" || echo "$f"; done | sort)
  if [ "$want" = "$got" ]; then echo "PASS files: regenerated set"; else
    echo "FAIL files: regenerated set"; diff <(echo "$want") <(echo "$got") | sed 's/^/  /'; return 1; fi
}

runs_check() {
  local list=$1 expr log rc=0
  expr=$(awk 'NF{printf "%stest(=%s)", (n++?" | ":""), $0}' "$list")
  log=$(mktemp -p "${TMPDIR:-/tmp}" gate-mwr-XXXX.log)
  (cd "$plant" && CARGO_TARGET_DIR=${PLANT_TARGET:-$plant/target} cargo nextest run --locked \
     --workspace --no-fail-fast -E "$expr" >"$log" 2>&1) || true
  local want_fail="fj1_guard::fj1_first_card_outputs_gain_only_j1_lines
fj2_guard::fj2_root_outputs_gain_only_j2_lines
fj3_kits::fj3_kit_outputs_gain_only_j3_lines"
  local failed passed n
  failed=$(grep -E '^\s+FAIL \[' "$log" | awk '{print $NF}' | sort -u)
  passed=$(grep -E '^\s+PASS \[' "$log" | awk '{print $NF}' | sort -u | wc -l)
  n=$(grep -c . "$list")
  if [ "$failed" = "$want_fail" ]; then echo "PASS runs: only the three captured-base tests fail"; else
    echo "FAIL runs: failed set"; diff <(echo "$want_fail") <(echo "$failed") | sed 's/^/  /'; rc=1; fi
  if [ "$((passed + 3))" -eq "$n" ]; then echo "PASS runs: $passed of $n passed by exact name"; else
    echo "FAIL runs: $passed passed + 3 failed != $n named (log $log)"; rc=1; fi
  grep -E '^\s+Summary' "$log" | sed 's/^ */  /'
  return $rc
}

case $mode in
  check)
    export GATE_RUN_LIST; GATE_RUN_LIST=$(mktemp -p "${TMPDIR:-/tmp}" gate-mwr-XXXX.txt)
    rc=0
    py_checks "$spec" "$tsv" all || rc=1
    files_check || rc=1
    runs_check "$GATE_RUN_LIST" || rc=1
    [ $rc = 0 ] && echo "gate: PASS" || echo "gate: FAIL"
    exit $rc ;;
  red)
    rc=0
    log=$(mktemp -p "${TMPDIR:-/tmp}" gate-mwr-red-XXXX.log)
    (cd "$base" && CARGO_TARGET_DIR=${BASE_TARGET:-$base/target} cargo nextest run --locked --workspace \
       --no-fail-fast -E 'test(=m9_guard::e88_opens_soon_time_path_block_lock) | test(=m11_current::e88_current_short_block_wait_at_once)' \
       >"$log" 2>&1) || true
    for row in m9_guard::e88_opens_soon_time_path_block_lock m11_current::e88_current_short_block_wait_at_once; do
      if grep -qE "^\s+FAIL \[.*$row\$" "$log"; then echo "PASS red: $row fails before E88"; else echo "FAIL red: $row"; rc=1; fi
    done
    grep -q '"after 12 days"' "$log" && echo 'PASS red: today prints "after 12 days"' || { echo 'FAIL red: "after 12 days"'; rc=1; }
    grep -q 'opens less than 1 hour after each deposit confirms' "$log" && echo 'PASS red: today prints "less than 1 hour"' || { echo 'FAIL red: "less than 1 hour"'; rc=1; }
    f=$base/crates/mr-codec/tests/m9_guard.rs
    cp "$f" "$f.gate-orig"
    sed -n '/^fn e88_blocks_wait_text_table/,/^}/p' "$plant/crates/mr-codec/tests/m9_guard.rs" | sed '1i #[test]' >>"$f"
    blog=$(mktemp -p "${TMPDIR:-/tmp}" gate-mwr-red-build-XXXX.log)
    (cd "$base" && CARGO_TARGET_DIR=${BASE_TARGET:-$base/target} cargo test --locked -p mr-codec --test codec_tests --no-run >"$blog" 2>&1) && brc=0 || brc=1
    mv "$f.gate-orig" "$f"
    if [ $brc = 1 ] && grep -q 'E0432' "$blog" && grep -q 'blocks_wait_text' "$blog"; then
      echo "PASS red: e88_blocks_wait_text_table does not compile before E88 (E0432, no blocks_wait_text in hot)"; else
      echo "FAIL red: table row build (log $blog)"; rc=1; fi
    [ $rc = 0 ] && echo "gate --red: PASS" || echo "gate --red: FAIL"
    exit $rc ;;
  self)
    tmp=$(mktemp -d -p "${TMPDIR:-/tmp}" gate-mwr-self-XXXX)
    caught=0
    plantcase() { # name, file to mutate (spec|tsv), python replace
      local name=$1 which=$2 old=$3 new=$4 s=$spec t=$tsv
      if [ "$which" = spec ]; then s=$tmp/spec.md; python3 -I -c 'import sys;p,o,n,d=sys.argv[1:5];x=open(p).read();assert x.count(o)>=1,o;open(d,"w").write(x.replace(o,n,1))' "$spec" "$old" "$new" "$s"
      else t=$tmp/t.tsv; python3 -I -c 'import sys;p,o,n,d=sys.argv[1:5];x=open(p).read();assert x.count(o)>=1,o;open(d,"w").write(x.replace(o,n,1))' "$tsv" "$old" "$new" "$t"; fi
      if py_checks "$s" "$t" static >"$tmp/out" 2>&1; then echo "FAIL self-test: $name not caught"; else
        echo "PASS self-test: $name caught ($(grep -m1 '^FAIL' "$tmp/out"))"; caught=$((caught + 1)); fi
    }
    plantcase "table text" spec '| 144 | 144 blocks (21 to 27 hours) |' '| 144 | 144 blocks (21 to 26 hours) |'
    plantcase "example text" spec 'example: m11_address::m11_address_single_key_warn | key @1 alone spends after 2,016 blocks (12 to 16 days)' 'example: m11_address::m11_address_single_key_warn | key @1 alone spends after 12 days'
    plantcase "tsv new string" tsv 'D and ((B 4,320 blocks (27 to 33 days) after each deposit confirms) or C)' 'D and ((B 4,320 blocks (27 to 34 days) after each deposit confirms) or C)'
    plantcase "form in a manual line" spec '4,800 blocks (30 to 37 days)' '4,800 blocks (30 to 36 days)'
    plantcase "cite past end" spec '`kits.rs:5205-5216`' '`kits.rs:5205-99999`'
    rm -rf "$tmp"
    [ $caught = 5 ] && { echo "self-test: PASS (5 of 5 caught)"; exit 0; } || { echo "self-test: FAIL ($caught of 5)"; exit 1; } ;;
esac
